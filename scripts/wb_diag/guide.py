"""Bounded navigation in the local agent manual. No user-supplied paths."""
import re

from . import ROOT
from .common import local_path, read_file, require


MANUAL = 'docs/guides/agent-diagnostics.md'
MARKER = re.compile(r'<!-- wb:([a-z][a-z0-9-]{0,47}) -->')


def sections(lines):
    """Read the stable key below each heading outside backtick fences."""
    starts = {}
    titles = set()
    marker_line = None
    fenced = False
    for i, line in enumerate(lines):
        if line.startswith('```'):
            fenced = not fenced
        elif not fenced and line.startswith(('# ', '## ', '### ')):
            title = line.split(' ', 1)[1].strip()
            marker_line = i + 1
            marker = MARKER.fullmatch(lines[marker_line].rstrip()) if marker_line < len(lines) else None
            require(title and marker, 'guide-outline-changed')
            key = marker[1]
            require(title not in titles and key not in starts, 'duplicate-guide-heading')
            titles.add(title)
            starts[key] = (title, i)
        elif not fenced and line.startswith('<!-- wb:'):
            require(i == marker_line, 'guide-outline-changed')
    require(not fenced and starts, 'guide-outline-changed')
    ends = [i for _, i in starts.values()][1:] + [len(lines)]
    return {key: (title, start, end) for (key, (title, start)), end in zip(starts.items(), ends)}


def render(topic):
    lines = read_file(local_path(ROOT / MANUAL), 256 * 1024).decode('utf-8').splitlines(keepends=True)
    spans = sections(lines)
    if topic is None:
        text = 'wb.py guide TOPIC\n' + ''.join(f'{key}  {title}\n' for key, (title, _, _) in spans.items())
    else:
        require(topic in spans, 'unknown-guide-topic')
        _, start, end = spans[topic]
        # Show a blank line instead of the key, retaining source line numbers.
        lines[start + 1] = '\n'
        text = f'[{MANUAL}:{start + 1}–{end}]\n' + ''.join(lines[start:end])
    require(len(text.encode()) <= 8192, 'guide-section-too-large')
    return text
