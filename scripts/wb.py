#!/usr/bin/env python3
"""WinBridge read-only agent tools for a local Debian checkout."""

import argparse
import subprocess
import sys

from wb_diag import brief, cost, query
from wb_diag.common import DiagnosticError, encode, identifier, require


def arguments():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    entry = commands.add_parser('brief', help='bounded session context from Git and five documents')
    entry.add_argument('--agent', help='also include docs/agents/<number>.md')
    entry.add_argument('--peer', action='append', default=[],
                       help='compare with origin/<branch>, repeat for additional peers')
    views = {}
    for name in ('summary', 'events'):
        views[name] = view = commands.add_parser(name, help='offline ' + name + ' for one saved source')
        view.add_argument('source', help='result directory, state.json or bootstrap-{failure,handoff}.json')
        view.add_argument('--update-id', help='require this exact bound update UUID')
        view.add_argument('--snapshot', help='require this exact snapshot digest from an earlier read')
    view = views['events']
    view.add_argument('--actor', action='append', choices=('runner', 'cargo', 'libtest', 'worker', 'operator'))
    view.add_argument('--phase', action='append', help='exact command, operator action or bootstrap phase')
    view.add_argument('--status', action='append', help='exact saved status or phase outcome')
    view.add_argument('--level', action='append', choices=('info', 'warning', 'error', 'unknown'))
    view.add_argument('--task-id')
    view.add_argument('--since', help='inclusive ISO timestamp with timezone')
    view.add_argument('--until', help='exclusive ISO timestamp with timezone')
    view.add_argument('--limit', type=int, default=20)
    view.add_argument('--max-bytes', type=int, default=8192)
    view.add_argument('--cursor', help='nextCursor from the same snapshot and filters')
    wait = commands.add_parser('watch', help='wait for a local operator checkpoint change (no RPC)')
    wait.add_argument('source', help='state.json')
    wait.add_argument('--after', help='changeToken returned by summary or watch')
    wait.add_argument('--seconds', type=int, default=30, help='0..900, independent of the operator')
    compare = commands.add_parser('cost', help='rank elapsed times in comparable saved Windows reports')
    compare.add_argument('sources', nargs='+', help='one to 32 result directories')
    compare.add_argument('--focus', help='show sequential test intervals for this command')
    compare.add_argument('--limit', type=int, default=3, help='1..10 rows')
    return parser.parse_args()


def run(args):
    if args.command == 'cost':
        return cost.compare(args.sources, args.focus, args.limit)
    if args.command == 'watch':
        return query.watch(args.source, args.after, args.seconds)
    snapshot = query.load(args.source)
    if args.snapshot is not None:
        require(args.snapshot == snapshot.sha, 'source-changed')
    if args.update_id is not None:
        require(snapshot.scope.get('updateId') == identifier(args.update_id), 'update-id-mismatch')
    return query.summary(snapshot) if args.command == 'summary' else query.page(snapshot, args)


def main():
    args = arguments()
    if args.command == 'brief':
        try:
            sys.stdout.write(brief.render(args.agent, args.peer))
            return 0
        except ValueError as exc:
            print(str(exc), file=sys.stderr)
        except (OSError, subprocess.SubprocessError):
            print('Проверьте checkout, документы и локальные refs. Прочитайте исходные файлы.', file=sys.stderr)
        return 2
    try:
        print(encode(run(args)))
        return 0
    except DiagnosticError as exc:
        reason = str(exc)
    except OSError:
        reason = 'source-unavailable'
    except (ValueError, KeyError, TypeError, AttributeError, IndexError, OverflowError, RecursionError):
        reason = 'invalid-or-incomplete-evidence'
    # No traceback containing command lines, payloads or private paths.
    print(encode(dict(error=reason, live=False, outcome='indeterminate')), file=sys.stderr)
    return 2


if __name__ == '__main__':
    sys.exit(main())
