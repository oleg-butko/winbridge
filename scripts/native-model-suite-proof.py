"""Verify one complete model-test execution against its reviewed test contract."""
import re


def verify(log, selected, *, required, ignored):
    log = re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]', '', log)
    names = re.findall(r'^test ([A-Za-z0-9_:]+) \.\.\.', log, re.M)
    skipped = re.findall(r'^test ([A-Za-z0-9_:]+) \.\.\. ignored[^\r\n]*\r?$', log, re.M)
    runs = re.findall(r'^running ([0-9]+) tests?\s*$', log, re.M)
    summaries = re.findall(
        r'^test result: ok\. ([0-9]+) passed; 0 failed; ([0-9]+) ignored;', log, re.M)
    if (len(runs) != 1 or len(summaries) != 1
            or len(re.findall(r'^test result:', log, re.M)) != 1
            or len(names) != len(set(names))
            or not names or any(selected not in name for name in names)
            or int(runs[0]) != len(names)
            or sum(map(int, summaries[0])) != len(names)
            or int(summaries[0][1]) != len(skipped)
            or sorted(skipped) != sorted(ignored)
            or not set(required) <= set(names) - set(skipped)):
        raise ValueError('Model execution differs from its required/ignored test contract')
    return {'passed': int(summaries[0][0]), 'ignored': len(skipped)}
