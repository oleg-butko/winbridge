"""Reuse exact locations from a source page or a committed investigation excerpt."""
import re

from .common import digest, encode, require


def index_page(before, commit):
    error = 'invalid-source-page'
    require(isinstance(before, dict) and before.get('live') is False, error)
    if 'code' in before:
        code = before['code']
        require(before.get('evidence') == 'local-index' and before.get('releaseValidated') is False
                and isinstance(code, dict) and code.get('status') == 'hint'
                and code.get('sameBuildVerified') is False, error)
        first, last, lines = code.get('first'), code.get('last'), code.get('lines')
        require(type(first) is int and type(last) is int and isinstance(lines, list)
                and 0 < len(lines) <= min(96, last - first + 1), error)
        before = dict(commit=code.get('commit'), live=False, offset=0, next=None, selectedLines=len(lines),
                      blocks=[dict(path=code.get('path'), start=first, lines=lines)])
    require(before.get('commit') == commit, 'source-commit-mismatch')
    required = {'commit', 'live', 'offset', 'next', 'selectedLines', 'blocks'}
    require(set(before) in (required, required | {'terms'}), error)
    blocks = before['blocks']
    offset, total = before['offset'], before['selectedLines']
    require(isinstance(blocks, list) and type(offset) is int and type(total) is int
            and 0 <= offset <= total, error)
    locations = {}
    for block in blocks:
        require(isinstance(block, dict) and set(block) == {'path', 'start', 'lines'}, error)
        path, start, lines = block['path'], block['start'], block['lines']
        require(isinstance(path, str) and path and type(start) is int and start > 0
                and isinstance(lines, list) and lines, error)
        for number, text in enumerate(lines, start):
            require(isinstance(text, str) and (path, number) not in locations, error)
            locations[path, number] = text
    end = offset + len(locations)
    cursor = before['next']
    require((locations or total == 0) and end <= total, error)
    if end == total:
        require(cursor is None, error)
    else:
        require(isinstance(cursor, str) and re.fullmatch(r'[0-9a-f]{20}-' + str(end), cursor), error)
    return locations


def compact(before, page):
    prior = index_page(before, page['commit'])
    windows = []
    reused = 0
    for block in page['blocks']:
        path, start = block['path'], block['start']
        parts = []
        for number, text in enumerate(block['lines'], start):
            if (path, number) not in prior:
                parts.append(text)
                continue
            require(prior[path, number] == text, 'source-line-mismatch')
            reused += 1
            if parts and isinstance(parts[-1], dict):
                parts[-1]['seen'] += 1
            else:
                parts.append({'seen': 1})
        windows.append(dict(path=path, start=start, parts=parts))
    if not reused:
        return page
    result = {k: v for k, v in page.items() if k != 'blocks'}
    result.update(baseSha256=digest(encode(before).encode()), reusedLines=reused, windows=windows)
    # Metadata can cost more than the repeated text. Never enlarge a response.
    return result if len(encode(result)) < len(encode(page)) else page
