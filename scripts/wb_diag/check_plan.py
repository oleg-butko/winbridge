"""Advisory check selection. Read local Git and bounded pilot inputs only, never execute a suggested check."""
from collections import Counter
import hashlib
import json
import os
import stat
from pathlib import Path
import re
import subprocess

from . import ROOT
from .common import DiagnosticError


CONTEXTS = ('release', 'vertical-stage', 'outside-dev', 'compatibility', 'package', 'main33')
FULL = 'python3 scripts/check-updater.py --mode full'
DEV = 'python3 scripts/check-updater.py'
SCAFFOLD = 'npm run check:scaffold'
CLI = 'python3 scripts/test-wb.py'
EXPORT = 'python3 scripts/test-export-source.py'
TRANSFERS = 'python3 scripts/test-storage-transfers.py'
INBOX = 'python3 scripts/test-storage-inbox.py'

# Rules accumulate across all layers of the diff. A full requirement cannot be
# cancelled by a second, lower-risk path. Unknowns never authorize a smaller run.
REQUIRED = {
    'docs': (SCAFFOLD,),
    'html': ('browser-review',),
    'agent-rules': (SCAFFOLD, 'review-agent-rules'),
    'diagnostics': (CLI, EXPORT),
    'review-benchmark': ('python3 scripts/benchmark-plan-review.py',),
    'pilot': (CLI, EXPORT, 'python3 scripts/test-d5-pilot.py'),
    'export': (EXPORT,),
    'storage-inbox': (TRANSFERS, INBOX, CLI, EXPORT),
    'storage-transfers': (TRANSFERS, INBOX, EXPORT),
    'storage-audit': (TRANSFERS, 'python3 scripts/test-storage-audit.py', 'python3 scripts/test-storage-owners.py', INBOX, EXPORT),
    'storage-owners': (TRANSFERS, 'python3 scripts/test-storage-owners.py', INBOX, EXPORT),
    'agent-tmp': ('python3 scripts/test-agent-tmp.py', 'python3 scripts/test-storage-owners.py', INBOX, EXPORT),
    'scaffold': (SCAFFOLD,),
    'selection': ('review-check-selection',),
    'operator': ('python3 scripts/test-installed-update-operator.py',),
    'cycle': ('python3 scripts/test-installed-cycle.py',),
    'desktop-proof': ('python3 scripts/test-desktop-prepare-proof.py',),
    'observer': ('python3 scripts/test-observe-updater-run-native.py',),
    'prebuilt': ('python3 scripts/test_prebuilt_test_report.py',),
    'installed-observation': ('windows-installed-observation',),
    'test-recovery': ('windows-test-recovery',),
    'gui-progress': ('windows-gui-progress',),
    'runtime-repair': ('python3 scripts/test_repair_runtime.py', 'windows-repair-recovery'),
    'main33-wiring': ('python3 scripts/test-update-two-generations-wiring.py', 'Main33', 'context-integration'),
    'service-main': ('python3 scripts/test-multi-controller-inputs.py',
                     'python3 scripts/test-update-original-session-proof.py',
                     'python3 scripts/test-update-activation-resident-proof.py', 'review-service-scenarios'),
    'installed-test': ('windows-installed-scenario',),
    'launcher-control': ('python3 scripts/test_launcher_control.py', 'windows-launcher-recovery'),
    'health-actor': ('python3 scripts/test-update-activation-resident-proof.py', 'windows-health-actor'),
    'idle-diagnostics': ('python3 scripts/test-worker-idle-diagnostics.py', 'windows-idle-observation'),
    'windows-runner': ('windows-runner-validation',),
    'profile': ('python3 scripts/test-updater-dev.py',),
    'retention': ('python3 scripts/test_updater_archive_retention.py',
                  'python3 scripts/test_update_attempt_retention.py', 'review-recovery-scope'),
    'ui-test': ('npm run test:ui',),
    'workflow-drafts': ('npm run test:workflow-drafts',),
    'request-context': ('npm run test:request-context',),
    'updater': (DEV, 'updater-failure-cases'),
    'protocol': (FULL, 'compatibility-and-generation'),
    'transport': (FULL, 'transport-integration'),
    'interface': (FULL, 'desktop-worker-integration'),
    'package': (FULL, 'installation-and-recovery'),
    'process': (FULL, 'ownership-and-recovery'),
    'build': (FULL, 'review-build-inputs'),
    'runtime': (FULL, 'review-shared-contracts'),
    'unknown': ('classify-unmapped-changes',),
}
REVIEW = {'retention', 'unknown', 'selection', 'agent-rules', 'build', 'runtime', 'updater', 'process', 'package'}


SCRIPT_AREAS = {
    'scripts/d5-pilot.py': 'pilot',
    'scripts/test-d5-pilot.py': 'pilot',
    'scripts/transfer_ledger.py': 'storage-transfers',
    'scripts/storage_transfers.py': 'storage-transfers',
    'scripts/test-storage-transfers.py': 'storage-transfers',
    'scripts/storage_growth.py': 'storage-inbox',
    'scripts/storage_inbox.py': 'storage-inbox',
    'scripts/test-storage-inbox.py': 'storage-inbox',
    'scripts/storage_owners.py': 'storage-owners',
    'scripts/test-storage-owners.py': 'storage-owners',
    'scripts/storage_review.py': 'storage-audit',
    'scripts/storage_audit.py': 'storage-audit',
    'scripts/test-storage-audit.py': 'storage-audit',
    'scripts/agent_tmp.py': 'agent-tmp',
    'scripts/test-agent-tmp.py': 'agent-tmp',
    'scripts/test-desktop-prepare-proof.py': 'desktop-proof',
    'scripts/test-installed-update-operator.py': 'operator',
    'scripts/test-installed-cycle.py': 'cycle',
    'scripts/test-observe-updater-run-native.py': 'observer',
    'scripts/test_prebuilt_test_report.py': 'prebuilt',
}


def classify(path):
    if path == 'AGENTS.md' or path.endswith('/AGENTS.md'):
        return {'agent-rules'}
    if re.fullmatch(r'(?:apps|crates|modules)/[a-z0-9_-]+/README[.]md', path):
        return {'docs'}
    if path == 'README.md' or (path.startswith('docs/') and path.endswith(('.md', '.rst', '.html'))):
        return {'docs', 'html'} if path.endswith('.html') else {'docs'}
    if path == 'scripts/benchmark-plan-review.py':
        return {'review-benchmark', 'diagnostics', 'selection'}
    if path == 'scripts/wb_diag/review_session.py':
        return {'agent-tmp', 'diagnostics', 'selection'}
    if path == 'scripts/wb_diag/run_task.py':
        return {'diagnostics', 'profile'}
    if path in ('scripts/wb_diag/plan_history.py', 'scripts/wb_diag/plan_rust.py', 'scripts/wb_diag/plan_review.py'):
        return {'diagnostics', 'selection'}
    if path == 'scripts/wb_diag/check_plan.py':
        # check-updater.py re-computes the complete plan before accepting a saved selection.
        return {'diagnostics', 'selection', 'profile'}
    if path in ('scripts/wb.py', 'scripts/test-wb.py', 'scripts/wb_plan_cases.py'):
        return {'diagnostics', 'selection'}
    if path in ('scripts/wb_cargo_cases.py', 'scripts/wb_cost_cases.py', 'scripts/wb_catalog_cases.py',
                'scripts/wb_test_support.py', 'scripts/wb_local_cases.py', 'scripts/wb_observation_cases.py'):
        return {'diagnostics'}
    if path in ('scripts/wb_diag/brief.py', 'scripts/wb_diag/storage.py'):
        return {'diagnostics', 'storage-inbox'}
    if re.fullmatch('scripts/wb_diag/[a-z_0-9]+[.]py', path):
        return {'diagnostics'}
    if path in SCRIPT_AREAS:
        return {SCRIPT_AREAS[path], 'selection'}
    if path in ('scripts/update-installed.py', 'scripts/installed_cycle.py',
                'scripts/installed-update-action.ps1', 'scripts/finish-installed-cycle.ps1',
                'scripts/finish-test-cycle.ps1'):
        return {'operator', 'cycle', 'package'}
    if path in ('scripts/validate-desktop-prepare-native.py', 'scripts/validate-desktop-idle-native.py'):
        return {'desktop-proof', 'interface', 'selection'}
    if path == 'scripts/observe-updater-run-native.py':
        return {'observer', 'selection'}
    if path in ('scripts/observe-installed-desktop.ps1', 'scripts/observe-installed-tray.ps1',
                'scripts/observe-installed-history.py'):
        areas = {'installed-observation', 'operator', 'cycle', 'package', 'selection'}
        if path.endswith('.ps1'):
            areas.update(('interface', 'process'))
        return areas
    if path in ('scripts/archive-test-creation.py', 'scripts/test-creation-recovery.ps1',
                'scripts/complete-test-rollback.ps1', 'scripts/recover-windows-test-runtime.ps1',
                'scripts/recover-test-build.ps1'):
        return {'test-recovery', 'operator', 'cycle', 'package', 'process', 'selection'}
    if path == 'scripts/lib/test-activation-archive-native.cs':
        return {'test-recovery', 'operator', 'cycle', 'package', 'process', 'selection', 'retention'}
    if path == 'scripts/launcher-journal-probe.ps1':
        return {'launcher-control', 'operator', 'cycle', 'package', 'process', 'selection'}
    if path == 'scripts/test-installed-gui-progress.ps1':
        return {'gui-progress', 'installed-test', 'cycle', 'interface', 'selection'}
    if path in ('scripts/repair_runtime.py', 'scripts/test_repair_runtime.py', 'scripts/repair-windows-runtime.ps1'):
        return {'runtime-repair', 'process', 'package', 'selection'}
    if path in ('scripts/test-update-two-generations-wiring.py', 'scripts/run-update-two-generations-main-native.py',
                'scripts/verify-update-two-generations-main-native.py'):
        return {'main33-wiring', 'package', 'selection'}
    if path in ('scripts/run-update-service-main-native.py', 'scripts/verify-update-service-main-native.py'):
        return {'service-main', 'main33-wiring', 'profile', 'package', 'selection'}
    if path in ('scripts/test-windows-installed-update-cycle.ps1',
                'scripts/test-windows-installed-update-chain.ps1',
                'scripts/test-windows-installed-update-desktop.ps1',
                'scripts/test-windows-installed-update-refusal.ps1',
                'scripts/test-windows-installed-helper-recovery.ps1'):
        areas = {'installed-test', 'package', 'process', 'selection', 'cycle'}
        if path != 'scripts/test-windows-installed-helper-recovery.ps1':
            areas.add('interface')
        return areas
    if path in ('scripts/launcher-control.py', 'scripts/test_launcher_control.py'):
        return {'launcher-control', 'package', 'process', 'selection'}
    if path == 'scripts/test-update-health-actor.ps1':
        return {'health-actor', 'package', 'process', 'selection'}
    if path in ('scripts/measure-worker-idle.ps1', 'scripts/diagnose-worker-idle-native.py', 'scripts/test-worker-idle-diagnostics.py'):
        return {'idle-diagnostics', 'selection'}
    if path == 'scripts/test-compiler-cache-native.ps1':
        return {'windows-runner', 'prebuilt', 'profile', 'build', 'selection'}
    if path in ('scripts/prebuilt-test-report.py', 'scripts/lib/prebuilt-test-pair.ps1',
                'scripts/lib/run-prebuilt-libtest.ps1', 'scripts/lib/measure-libtest.ps1'):
        return {'prebuilt', 'profile', 'build', 'selection'}
    if path == 'docs/agents/focus-v1-examples.json':
        return {'docs', 'selection', 'diagnostics'}
    if path == CATALOG:
        return {'build', 'selection', 'profile', 'diagnostics'}
    if path in ('scripts/check-updater.py', 'scripts/updater-check-profiles.json', 'scripts/test-updater-dev.py'):
        return {'build', 'selection', 'profile'}
    if path in ('scripts/maintain-updater-archives.ps1', 'scripts/updater_archive_retention.py',
                'scripts/test_updater_archive_retention.py', 'scripts/maintain-update-attempts.ps1',
                'scripts/update_attempt_retention.py', 'scripts/test_update_attempt_retention.py'):
        return {'retention'}
    if path == 'scripts/check-scaffold.mjs':
        return {'build', 'selection', 'scaffold'}
    if path in ('scripts/export-source.py', 'scripts/test-export-source.py'):
        return {'build', 'selection', 'export'}
    if path == 'scripts/test-request-context.mjs':
        return {'interface', 'request-context'}
    if path == 'scripts/test-workflow-drafts.mjs':
        return {'interface', 'workflow-drafts'}
    if path == 'scripts/validate-ui.mjs':
        return {'interface', 'ui-test'}
    if path in ('package.json', 'package-lock.json', 'vite.config.ts') or path.startswith(
            ('ui/', 'apps/controller/', 'apps/desktop/', 'crates/controller-runtime/')):
        return {'interface'}
    if path.startswith('crates/protocol/'):
        return {'protocol'}
    if path.startswith('crates/transport/'):
        return {'transport'}
    if path.startswith('crates/build-identity/'):
        return {'package'}
    if path.startswith('crates/platform/'):
        return {'process'}
    if path.startswith('apps/update/src/') and path.endswith('.rs'):
        module = path.split('/')[3].split('.')[0]
        if module.startswith(('runtime_', 'state_backup', 'journal', 'installed_set', 'build',
                              'archive', 'artifact', 'candidate', 'bootstrap', 'activation',
                              'unstarted_recovery', 'worker_compatibility')):
            return {'updater', 'package'}
        if module.startswith('desktop_'):
            return {'updater', 'interface'}
        if module in ('supervisor', 'shutdown', 'drain', 'compatible_drain'):
            return {'updater', 'process'}
        return {'updater'}
    if path in ('Cargo.toml', 'Cargo.lock') or path.endswith(('/Cargo.toml', '/build.rs')):
        return {'build'}
    if path.startswith(('apps/worker/', 'crates/core/', 'crates/worker-runtime/',
                        'crates/update-runtime/', 'modules/')):
        return {'runtime'}
    return {'unknown'}


def git(*args):
    # Keep repository selection local even when invoked from a Git hook.
    env = {k: v for k, v in os.environ.items() if not k.startswith('GIT_')}
    env.update(GIT_OPTIONAL_LOCKS='0', GIT_NO_LAZY_FETCH='1', GIT_TERMINAL_PROMPT='0',
               GIT_ALLOW_PROTOCOL='')
    return subprocess.run(['git', '--no-replace-objects', '-C', str(ROOT), '-c', 'core.fsmonitor=false',
                           *args], check=True, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                          timeout=15, env=env).stdout


def revision(ref):
    if not re.fullmatch(r'[a-zA-Z0-9_][a-zA-Z0-9_./~^-]{0,255}', ref):
        return None
    try:
        return git('rev-parse', '--verify', '--end-of-options', ref + '^{commit}').strip().decode('ascii')
    except subprocess.CalledProcessError:
        return None


def paths(*args):
    return {os.fsdecode(p) for p in git(*args).split(b'\0') if p}


def diff(*refs):
    return paths('diff', '--name-only', '-z', '--no-renames', '--no-ext-diff', '--no-textconv',
                 '--ignore-submodules=none', *refs, '--')


PHYSICAL = 'apps/update/src/runtime_replacement/physical.rs'
REPLACEMENT = 'runtime-replacement'
CATALOG = 'scripts/updater-focus-catalog.json'


def read_regular(relative, limit, *, single_link=False):
    # Open each component relative to its parent. Reject links, devices and oversized inputs.
    parent = os.open(ROOT, os.O_DIRECTORY | os.O_RDONLY)
    try:
        for part in Path(relative).parts[:-1]:
            child = os.open(part, os.O_DIRECTORY | os.O_RDONLY | os.O_NOFOLLOW, dir_fd=parent)
            os.close(parent)
            parent = child
        name = Path(relative).name
        if not stat.S_ISREG(os.stat(name, dir_fd=parent, follow_symlinks=False).st_mode):
            raise ValueError
        fd = os.open(name, os.O_RDONLY | os.O_NONBLOCK | os.O_NOFOLLOW, dir_fd=parent)
        with os.fdopen(fd, 'rb') as source:
            before = os.fstat(fd)
            if not stat.S_ISREG(before.st_mode) or before.st_size > limit or (single_link and before.st_nlink != 1):
                raise ValueError
            data = source.read(before.st_size + 1)
            after = os.fstat(fd)
            if len(data) != before.st_size or before.st_ctime_ns != after.st_ctime_ns:
                raise ValueError
            return before.st_mode, data
    finally:
        os.close(parent)


def unique_fields(pairs):
    result = dict(pairs)
    if len(result) != len(pairs):
        raise ValueError
    return result


def focus_catalog():
    """Validate only the pilot vocabulary. Test membership belongs to the runner."""
    _, data = read_regular(CATALOG, 256 * 1024)
    value = json.loads(data.decode('utf-8'), object_pairs_hook=unique_fields)
    if (not isinstance(value, dict) or set(value) != {'schemaVersion', 'areas', 'groups'}
            or type(value['schemaVersion']) is not int or value['schemaVersion'] != 1
            or value['areas'] != {REPLACEMENT: [REPLACEMENT]}
            or not isinstance(value['groups'], dict) or not (
                {REPLACEMENT} <= set(value['groups']) <= {REPLACEMENT, 'supervisor-abort', 'journal-wal'})):
        raise ValueError
    for name, group in value['groups'].items():
        validate_focus_group(group, manual=name != REPLACEMENT)
    return value['areas'], hashlib.sha256(data).hexdigest()


def validate_focus_group(group, *, manual):
    if (not isinstance(group, dict) or set(group) != {'suite', 'requires', 'common', 'windows'}
            or group['requires'] != [] or group['suite'] != 'updater-unit-tests'):
        raise ValueError
    names = set()
    libtest = re.compile(r'[a-zA-Z_][a-zA-Z_0-9]*(?:::[a-zA-Z_][a-zA-Z_0-9]*)+')
    for platform in ('common', 'windows'):
        tests = group[platform]
        if not isinstance(tests, list) or (not tests and (platform == 'common' or not manual)):
            raise ValueError
        for name in tests:
            if not isinstance(name, str) or not libtest.fullmatch(name) or name in names:
                raise ValueError
            names.add(name)


def pilot_digest(report, layers):
    """Local comparison only. HEAD anchors committed files. Never scan arbitrary untracked data."""
    dirty = set().union(*(names for layer, names in layers.items() if layer != 'committed'))
    if dirty - {PHYSICAL}:
        return None
    inputs = {key: report[key] for key in ('base', 'mergeBase', 'head', 'context', 'layers')}
    if not dirty:
        entry = git('ls-tree', report['head'], '--', PHYSICAL)
        if not entry.startswith((b'100644 blob ', b'100755 blob ')):
            return None
    else:
        inputs['index'] = git('ls-files', '--stage', '-z', '--', PHYSICAL).hex()
        mode, data = read_regular(PHYSICAL, 4 * 1024 * 1024)
        inputs.update(mode=mode, content=hashlib.sha256(data).hexdigest())
    return hashlib.sha256(json.dumps(inputs, sort_keys=True, separators=(',', ':')).encode()).hexdigest()


def iteration(report, layers):
    """Focus v1. Only the runner owner's catalog can supply group IDs."""
    paths_changed = set().union(*layers.values())
    selected = PHYSICAL in paths_changed
    uncovered = sorted({area for path in paths_changed - {PHYSICAL} for area in classify(path)})
    blockers = set(report['problems'])
    if uncovered:
        blockers.add('outside-pilot')
    if report['unknownPathsCount']:
        blockers.add('unknown-path')
    if report['context']:
        blockers.add('full-context')
    digest = catalog_hash = None
    groups = []
    try:
        mapping, catalog_hash = focus_catalog()
        if selected:
            groups = mapping[REPLACEMENT]
    except FileNotFoundError:
        blockers.add('catalog-unavailable')
    except (OSError, ValueError, RecursionError):
        blockers.add('catalog-invalid')
    if selected:
        if not report['problems']:
            try:
                digest = pilot_digest(report, layers)
            except (OSError, ValueError, subprocess.SubprocessError):
                digest = None
        if not digest:
            blockers.add('snapshot-unavailable')
    else:
        blockers.add('no-pilot-match')
    areas = []
    if selected:
        areas.append(dict(id=REPLACEMENT, reason='physical-file-change',
                          layers=sorted(k for k, paths in layers.items() if PHYSICAL in paths)))
    return dict(schemaVersion=1, areas=areas,
                uncoveredAreas=uncovered, groups=groups, catalogSha256=catalog_hash,
                localInputsSha256=digest, verifiedArchive=None,
                blockers=sorted(blockers), automatic=bool(groups and catalog_hash and digest and not blockers),
                remaining='required')


def plan(base_ref, contexts, *, include_iteration=True):
    return inspect_plan(base_ref, contexts, include_iteration=include_iteration)[0]


def inspect_plan(base_ref, contexts, *, include_iteration=True):
    """Keep path sets internal, sharing the same collection with the review projection."""
    base = head = ancestor = None
    layers, issues = {}, set()
    try:
        if Path(os.fsdecode(git('rev-parse', '--show-toplevel').rstrip(b'\n'))) != ROOT.resolve():
            raise ValueError
        head = revision('HEAD')
        base = revision(base_ref)
        if not head:
            issues.add('missing-head')
        if not base:
            issues.add('missing-base')
        if head and base:
            try:
                bases = git('merge-base', '--all', base, head).splitlines()
            except subprocess.CalledProcessError:
                bases = []
            if len(bases) != 1:
                issues.add('no-unique-merge-base')
            else:
                ancestor = bases[0].decode('ascii')
                layers['committed'] = diff(ancestor, head)
        if head:
            layers['staged'] = diff('--cached', head)
        layers['unstaged'] = diff()
        layers['untracked'] = paths('ls-files', '--others', '--exclude-standard', '-z', '--')
        if git('ls-files', '-u', '-z', '--'):
            issues.add('unmerged-index')
        # Hidden changes must not silently reduce the recommended scope.
        if any(tag[:1] == b'S' or tag[:1].islower()
               for tag in git('ls-files', '-v', '-z', '--').split(b'\0')):
            issues.add('hidden-index-flags')
        if head != revision('HEAD') or base != revision(base_ref):
            issues.add('ref-changed')
    except (OSError, ValueError, subprocess.SubprocessError):
        issues.add('git-unavailable-or-incomplete')
    report = recommend(layers, contexts, issues=issues, base=base, head=head, ancestor=ancestor)
    if include_iteration:
        report['iteration'] = iteration(report, layers)
    return report, layers


def recommend(layers, contexts=(), *, issues=(), base=None, head=None, ancestor=None):
    """Select checks from an already collected snapshot without reading Git."""
    issues = set(issues)
    changed = set().union(*layers.values())
    counts = Counter(area for path in changed for area in classify(path))
    required = {check for area in counts for check in REQUIRED[area]}
    reasons = sorted(set(contexts or []))
    if reasons:
        required.update((FULL, 'context-integration'))
    if 'main33' in reasons:
        required.add('Main33')
    if not changed and not reasons and not issues:
        issues.add('empty-selection')
    if issues:
        required.add('resolve-git-scope')
    review = bool(issues or REVIEW.intersection(counts))
    return dict(base=base, head=head, mergeBase=ancestor, layers={k: len(v) for k, v in layers.items()},
                changedPaths=len(changed), scope=dict(sorted(counts.items())), unknownPathsCount=counts['unknown'],
                context=reasons, problems=sorted(issues), required=sorted(required),
                reasons={area: list(REQUIRED[area]) for area in sorted(counts)},
                recommended=['confirm-full-triggers'] if FULL not in required else ['coordinate-with-owner'],
                needsReview=review, status='needs-review' if review else 'advisory',
                executed=False, releaseValidated=False)


def compact(report):
    """Keep the decision, including manual gates, even on a partial Git comparison."""
    keys = ('head', 'required', 'needsReview', 'executed', 'releaseValidated')
    result = {key: report[key] for key in keys}
    for key in ('context', 'problems', 'unknownPathsCount'):
        if report[key]:
            result[key] = report[key]
    if report['base'] != report['head']:
        result['base'] = report['base']
    if report['mergeBase'] != report['base']:
        result['mergeBase'] = report['mergeBase']
    return result


def explain(report, query):
    """A projection only. Never accept this as a saved plan or grant a waiver."""
    result = dict(head=report['head'], base=report['base'], mergeBase=report['mergeBase'],
                  needsReview=report['needsReview'], problems=report['problems'],
                  context=report['context'], required=report['required'],
                  executed=False, releaseValidated=False, explanationOnly=True)
    if query == 'focus':
        focus = report['iteration']
        result.update(query=query, groups=focus['groups'], areas=focus['areas'],
                      uncoveredAreas=focus['uncoveredAreas'], blockers=focus['blockers'],
                      decision='eligible' if focus['automatic'] else 'blocked')
        return result

    check = {'full': FULL, 'updater-dev': DEV}.get(query, query)
    known = {item for items in REQUIRED.values() for item in items}
    if check not in known | {'Main33', 'context-integration', 'resolve-git-scope'}:
        raise DiagnosticError('unknown-check')
    triggers = sorted(area for area, checks in report['reasons'].items() if check in checks)
    contexts = []
    if check in (FULL, 'context-integration'):
        contexts = report['context']
    elif check == 'Main33' and 'main33' in report['context']:
        contexts = ['main33']
    if check in report['required']:
        decision = 'required'
    elif report['problems'] or report['unknownPathsCount']:
        decision = 'unresolved'
    else:
        decision = 'no-matching-rule'
    result.update(query=check, decision=decision, triggeredBy=triggers, triggeredContexts=contexts,
                  unknownPathsCount=report['unknownPathsCount'])
    return result
