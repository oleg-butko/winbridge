"""Bounded excerpts from the checkout. No fetch, network or worktree changes."""

from hashlib import sha256
import re
import subprocess
import sys

from . import ROOT

# name, exact heading (None means the beginning), body budget in UTF-8 bytes
SECTIONS = (
    ('README.md', None, 900),
    ('README.md', '## Повседневная разработка апдейтера', 2000),
    ('docs/handoff.md', None, 6500),
    ('docs/roadmap.md', None, 2400),
    ('docs/architecture.md', '## Компоненты и владение', 2700),
    ('docs/ux.md', '## Принцип', 1600),
)
MAX_BYTES = 30 * 1024


def compact_updates(path, lines, end, handoff):
    """Reference whole repeated update paragraphs in this response only."""
    if path not in ('docs/handoff.md', 'docs/roadmap.md'):
        return lines[:end]
    result = []
    start = 0
    while start < end:
        if lines[start].lstrip().startswith(('```', '~~~')):
            # Do not interpret code or subsequent blocks as update notices.
            result.extend(lines[start:end])
            break
        stop = start + 1
        if lines[start].startswith('**') and (start == 0 or not lines[start - 1].strip()):
            while stop < end and lines[stop].strip():
                stop += 1
        block = tuple(lines[start:stop])
        complete = stop == len(lines) or not lines[stop].strip()
        if complete and len(block) > 1 and block[0].endswith('**'):
            if path == 'docs/handoff.md':
                handoff.setdefault(block, (start + 1, stop))
            elif block in handoff:
                first, last = handoff[block]
                ref = f'[строки {start + 1}–{stop} совпадают с docs/handoff.md:{first}–{last} выше]'
                if len(ref.encode()) < len('\n'.join(block).encode()):
                    block = (ref,)
        result.extend(block)
        start = stop
    return result


def excerpt(path, lines, heading, budget, *, handoff=None):
    """Keep the initial handoff preamble even when a new incident precedes H2."""
    start = 0
    if heading:
        hits = [i for i, line in enumerate(lines) if line.strip() == heading]
        if len(hits) != 1:
            raise ValueError(f'{path}: раздел отсутствует или повторяется, прочитайте файл целиком')
        start = hits[0]
    stop = len(lines)
    if heading or path == 'docs/handoff.md':
        headers = [i for i, line in enumerate(lines) if line.startswith('## ')]
        following = [i for i in headers if i > start]
        # For handoff include the first dated section, even if there was a preamble.
        index = 0 if heading else 1
        if len(following) > index:
            stop = following[index]
    end, size = start, 0
    while end < stop:
        cost = len(lines[end].encode()) + 1
        if size + cost > budget:
            break
        size += cost
        end += 1
    if not any(line.strip() for line in lines[start:end]):
        raise ValueError(f'{path}: пустая выдержка, прочитайте файл целиком')
    visible = lines[start:end]
    if handoff is not None and start == 0:
        visible = compact_updates(path, lines, end, handoff)
    body = '\n'.join(visible).rstrip()
    notice = ''
    if end < stop:
        notice = f'\n[… лимит, продолжение {path}:{end + 1}–{stop}]'
    return f'[{path}:{start + 1}–{end} из {len(lines)}]\n{body}{notice}', end < stop


def git(*args):
    return subprocess.run(['git', '--no-optional-locks', *args], cwd=ROOT,
                          capture_output=True, check=True, timeout=10).stdout.decode().strip()


def git_brief(peers):
    if any(not re.fullmatch(r'origin/[a-zA-Z0-9_./-]+', peer) for peer in peers):
        raise ValueError('Укажите origin/имя-ветки')
    head = git('rev-parse', '--short', 'HEAD')
    branch = git('branch', '--show-current') or 'detached'
    main = git('rev-parse', '--short', 'origin/main')
    ahead, behind = git('rev-list', '--left-right', '--count', 'HEAD...origin/main').split()
    recent = git('for-each-ref', '--sort=-committerdate', '--no-merged=origin/main',
                 '--count=3', '--format=%(refname:short) %(objectname:short)', 'refs/remotes/origin')
    rows = [f'{branch} {head} · origin/main {main} · впереди {ahead}, позади {behind}',
            'Локальные refs, без fetch. До интеграции обновить. Вне origin/main (до 3 веток):',
            recent or '—']
    if peers:
        rows.append('Учитываются только коммиты. Проверить локальные правки и зависимости отдельно.')
    handoffs = {}
    for peer in dict.fromkeys(peers):
        other = git('rev-parse', '--verify', f'refs/remotes/{peer}^{{commit}}')
        base = git('merge-base', other, 'HEAD')

        def paths(revision):
            return set(git('diff', '--no-renames', '--name-only', '-z', base, revision).split('\0')) - {''}

        changed = paths(other)
        common = sorted(changed & paths('HEAD'))
        rows.append(f'{peer} {other[:8]} · общая база {base[:8]} · общих путей в коммитах {len(common)}')
        rows.extend(common[:10])
        if 'docs/handoff.md' in changed:
            handoffs[peer] = git('show', other + ':docs/handoff.md')
    return '\n'.join(rows), handoffs


def render(agent=None, peers=(), after=None, *, compact=False, inbox_agent=None):
    sections = list(SECTIONS)
    if inbox_agent is not None:
        if not re.fullmatch('[1-9][0-9]{0,2}', inbox_agent):
            raise ValueError('Для --inbox-agent нужен номер VM от 1 до 999')
        if sys.platform != 'linux':
            raise ValueError('--inbox-agent доступен только на Linux')
    if agent is not None:
        if not re.fullmatch('[0-9]{1,3}', agent):
            raise ValueError('Нужен числовой номер VM')
        sections.insert(0, (f'docs/agents/{agent}.md', None, 3200))
    status, handoffs = git_brief(peers)
    notes = [status, 'Выдержки из checkout. Это не проверка живых версий, lease и попыток.']
    # Fingerprint entire files, including content beyond the excerpt budget.
    paths = list(dict.fromkeys(path for path, _, _ in sections))
    scope = 'v1-' + (agent or 'base')
    prior = {}
    if after is not None:
        parts = after.split('.')
        if (parts[0] != scope or len(parts) != len(paths) + 2
                or not all(re.fullmatch('[a-f0-9]{32}', tag) for tag in parts[1:])):
            raise ValueError('Неверная метка brief или другой агент. Повторите без --after.')
        prior = dict(zip(['peers', *paths], parts[1:]))
    tags = {'peers': sha256(repr(handoffs).encode()).hexdigest()[:32]}
    if handoffs and tags['peers'] == prior.get('peers'):
        notes.append('Содержимое handoff коллег не изменилось.')
    else:
        for peer, handoff in handoffs.items():
            text, _ = excerpt('docs/handoff.md', handoff.splitlines(), None, 1800)
            notes.append('Данные из ветки ' + peer + ', могут отличаться от main.\n' + text)
    printed = {} if compact else None
    for path in paths:
        document = ROOT / path
        try:
            raw = document.read_bytes()
        except FileNotFoundError as exc:
            if agent and path == f'docs/agents/{agent}.md' and not document.is_symlink():
                advice = 'Уберите --agent и повторите без --after.'
                if sys.platform == 'linux' and not agent.startswith('0'):
                    advice += f' Для напоминаний используйте --inbox-agent {agent}.'
                raise ValueError(f'Нет персональной записи {path}. {advice}') from exc
            raise ValueError(f'Не найден документ или цель ссылки {path}') from exc
        except OSError as exc:
            raise ValueError(f'Не удалось прочитать {path}. Проверьте файл и права доступа.') from exc
        entries = [section for section in sections if section[0] == path]
        tags[path] = sha256(repr(entries).encode() + b'\0' + raw).hexdigest()[:32]
        try:
            lines = raw.decode('utf-8').splitlines()
        except UnicodeDecodeError as exc:
            raise ValueError(f'Не удалось прочитать {path} в UTF-8') from exc
        for _, heading, budget in entries:
            show = tags[path] != prior.get(path)
            text, _ = excerpt(path, lines, heading, budget, handoff=printed if show else None)
            if show:
                notes.append(text)
    if after is not None:
        unchanged = [path for path in paths if tags[path] == prior[path]]
        if unchanged:
            notes.append('Без изменений в checkout · ' + ', '.join(unchanged))
    token = 'briefToken ' + '.'.join([scope, *tags.values()])
    recipient = inbox_agent or agent
    if recipient and sys.platform == 'linux' and not recipient.startswith('0'):
        from storage_inbox import reminder
        message = reminder(ROOT, recipient)
        if message and len(('\n\n'.join([*notes, message, token]) + '\n').encode()) <= MAX_BYTES:
            notes.insert(1, message)
    notes.append(token)
    result = '\n\n'.join(notes) + '\n'
    if len(result.encode()) > MAX_BYTES:
        raise ValueError('Вход превышает 30 КиБ, прочитайте исходные разделы')
    return result


def task_context():
    """Narrow follow-up after session entry. Never creates a reusable briefToken."""
    notes = [f"HEAD {git('rev-parse', 'HEAD')} · локальные выдержки, без проверки процессов"]
    printed = {}
    for path, heading, budget in SECTIONS:
        if path in ('docs/handoff.md', 'docs/roadmap.md'):
            lines = (ROOT / path).read_text(encoding='utf-8').splitlines()
            text, _ = excerpt(path, lines, heading, budget, handoff=printed)
            notes.append(text)
    return '\n\n'.join(notes) + '\n'
