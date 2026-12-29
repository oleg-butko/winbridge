"""Bounded excerpts from the checkout. No fetch, network or worktree changes."""

import re
import subprocess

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


def excerpt(path, lines, heading, budget):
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
    body = '\n'.join(lines[start:end]).rstrip()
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
            lines = git('show', other + ':docs/handoff.md').splitlines()
            excerpt_text, _ = excerpt('docs/handoff.md', lines, None, 1800)
            rows.extend(['Данные из ветки ' + peer + ', могут отличаться от main.', excerpt_text])
    return '\n'.join(rows)


def render(agent=None, peers=()):
    sections = list(SECTIONS)
    if agent:
        if not re.fullmatch('[0-9]{1,3}', agent):
            raise ValueError('Нужен числовой номер VM')
        sections.insert(0, (f'docs/agents/{agent}.md', None, 3200))
    notes = [git_brief(peers), 'Выдержки из checkout. Это не проверка живых версий, lease и попыток.']
    for path, heading, budget in sections:
        lines = (ROOT / path).read_text(encoding='utf-8').splitlines()
        text, _ = excerpt(path, lines, heading, budget)
        notes.append(text)
    result = '\n\n'.join(notes) + '\n'
    if len(result.encode()) > MAX_BYTES:
        raise ValueError('Вход превышает 30 КиБ, прочитайте исходные разделы')
    return result
