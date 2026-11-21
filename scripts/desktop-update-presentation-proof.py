"""Independent checks for the explicit native offline desktop fixture."""
import json
from datetime import datetime
import re
from pathlib import PureWindowsPath


def need(condition, message):
    if not condition:
        raise ValueError(message)



def comparable_companion(value):
    # PowerShell ConvertFrom-Json materializes ISO instants as DateTime and
    # ConvertTo-Json trims trailing fractional zeros. Compare only this known
    # representation difference; preserve exact process fields and instant.
    result = dict(value)
    executions = []
    for row in value['executions']:
        capture = dict(row)
        for key in ('startedAt', 'finishedAt'):
            stamp = capture[key]
            match = re.fullmatch(r'(\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2})(?:\.([0-9]{1,7}))?Z', stamp)
            need(match is not None, 'Invalid captured process UTC timestamp')
            datetime.strptime(match[1], '%Y-%m-%dT%H:%M:%S')
            fraction = (match[2] or '').rstrip('0')
            capture[key] = match[1] + ('.' + fraction if fraction else '') + 'Z'
        executions.append(capture)
    result['executions'] = executions
    return result


def verify(result, files, *, require_interrupted_notice=False):
    expected = [
        'companion-worker-build', 'companion-policy-and-persistence',
        'updater-publication-and-offline-read', 'worker-attention', 'companion-desktop-build',
    ]
    need([group['name'] for group in result['commands']] == expected
         and all(type(group['exitCode']) is int and group['exitCode'] == 0
                 for group in result['commands']),
         'Offline presentation build/publication checks are incomplete')
    companion = json.loads(files['companion-report.json'].decode('utf-8-sig'))
    offline = json.loads(files['companion-updater-offline.json'].decode('utf-8-sig'))
    need(comparable_companion(result['companion']) == comparable_companion(companion)
         and companion.get('passed') is True
         and companion.get('platform') == 'windows'
         and companion.get('cleanupErrors') == []
         and companion.get('workerSurvivesQuit') is True
         and companion.get('updaterOffline') == offline,
         'Companion report or cleanup differs from offline evidence')
    need(all(type(row.get('pid')) is int and row['pid'] > 0
             and type(row.get('exitCode')) is int for row in companion['executions']),
         'An owned companion process has unresolved retirement')
    need(offline.get('passed') is True and offline.get('platform') == 'windows'
         and offline.get('error') is None, 'Native offline fixture failed')
    view = offline['observations']
    need(view.get('kind') == 'desktop_update_presentation_fixture'
         and view.get('syntheticFixture') is True
         and view.get('runtimeApplied') is False
         and all(view.get(key) is True for key in (
             'workerOffline', 'trayReady', 'webviewResultVisible',
             'invalidProjectionClearsOldResult', 'projectionRecoveryRendered')),
         'Incomplete offline presentation observations')
    if require_interrupted_notice:
        need(view.get('interruptedAttemptJournalCommandRendered') is True,
             'Interrupted attempt did not show its offline journal command')
    need(re.fullmatch(r'[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}', view['updateId']),
         'Invalid fixture update ID')
    captures = [row for row in companion['executions']
                if row['name'] == 'companion-updater-offline']
    need(len(captures) == 1, 'Expected exactly one offline desktop process')
    capture = captures[0]
    need(type(capture['pid']) is int and capture['pid'] > 0
         and capture['exitCode'] == 0 and capture['reportExists'] is True
         and PureWindowsPath(capture['executable']).name == 'winbridge-desktop.exe'
         and capture['arguments'][0] == '--validate-updater-offline',
         'Offline process did not complete with the expected entry point')
    rows = [json.loads(line) for name, raw in files.items()
            if name.startswith('desktop-') and name.endswith('.jsonl')
            for line in raw.decode('utf-8-sig').splitlines() if line]
    rows = [row for row in rows if row['pid'] == capture['pid']]
    starts = [row for row in rows if row['event'] == 'native.start']
    need(len(starts) == 1
         and starts[0]['details']['build']['sourceCommit'] == result['sourceCommit']
         and starts[0]['details']['build']['sourceDirty'] is False,
         'Offline desktop build differs from the pinned archive')
    need({'updater.status.unavailable', 'ui.close.request', 'native.exit.requested'}
         <= {row['event'] for row in rows},
         'Offline corruption and UI quit were not observed for the same process')
    background = [row for row in companion['executions']
                  if row['name'] == 'companion-background']
    need(len(background) == 1 and background[0]['arguments'] == ['--background']
         and type(background[0]['exitCode']) is int,
         'Expected one retired background desktop process')
    background_pid = background[0]['pid']
    need(type(background_pid) is int and background_pid > 0
         and companion['background']['pid'] == background_pid,
         'Background window evidence has a different process')
    samples = companion.get('backgroundWindows', [])
    need(len(samples) == 2, 'Two native background window observations required')
    for sample in samples:
        windows = sample['windows']
        need(sample['pid'] == background_pid and isinstance(windows, list)
             and sum(row['windowClass'] == 'Tauri Window' for row in windows) == 1,
             'Background evidence must include the same process and Tauri main window')
        for row in windows:
            need(type(row['visible']) is bool
                 and type(row['width']) is int and type(row['height']) is int
                 and type(row['clientWidth']) is int and row['clientWidth'] >= 0
                 and type(row['clientHeight']) is int and row['clientHeight'] >= 0
                 and type(row['handle']) is int and row['handle'] != 0,
                 'Invalid native background window observation')
            if row['visible']:
                helper = (row['windowClass'] == 'Tao Thread Event Target'
                          or re.fullmatch(r'local\.winbridge\.desktop\.[0-9a-f]{16}-sic',
                                          row['windowClass']))
                need(helper and (row['clientWidth'] <= 0 or row['clientHeight'] <= 0),
                     'Visible background application window')
    background_rows = [json.loads(line) for name, raw in files.items()
                       if name.startswith('desktop-') and name.endswith('.jsonl')
                       for line in raw.decode('utf-8-sig').splitlines() if line]
    background_rows = [row for row in background_rows if row['pid'] == background_pid]
    starts = [row for row in background_rows if row['event'] == 'native.start']
    need(len(starts) == 1 and starts[0]['details'].get('background') is True
         and starts[0]['details']['build']['sourceCommit'] == result['sourceCommit']
         and starts[0]['details']['build']['sourceDirty'] is False,
         'Background desktop build or launch mode differs')
    need(not any(row['event'] in ('native.show.begin', 'popup.show.begin', 'attention.presentation.begin')
                 or (row['event'] == 'window.focused' and row['details'].get('focused') is True)
                 for row in background_rows), 'Background startup presented or focused UI')
    tray = [row for row in background_rows if row['event'] == 'native.background.tray']
    need(len(tray) == 1 and tray[0]['details'].get('mainVisible') is False,
         'Background tray did not confirm hidden startup')
    return {'kind': view['kind'], 'processId': capture['pid'],
            'updateId': view['updateId'], 'runtimeApplied': False}
