"""Independent checks for the explicit native offline desktop fixture."""
import json
import re
from pathlib import PureWindowsPath


def need(condition, message):
    if not condition:
        raise ValueError(message)


def verify(result, files):
    expected = [
        'companion-worker-build', 'companion-policy-and-persistence',
        'updater-publication-and-offline-read', 'worker-attention', 'companion-desktop-build',
    ]
    need([group['name'] for group in result['commands']] == expected
         and all(group['exitCode'] == 0 for group in result['commands']),
         'Offline presentation build/publication checks are incomplete')
    companion = json.loads(files['companion-report.json'].decode('utf-8-sig'))
    offline = json.loads(files['companion-updater-offline.json'].decode('utf-8-sig'))
    need(result['companion'] == companion
         and companion.get('passed') is True
         and companion.get('platform') == 'windows'
         and companion.get('cleanupErrors') == []
         and companion.get('workerSurvivesQuit') is True
         and companion.get('updaterOffline') == offline,
         'Companion report or cleanup differs from offline evidence')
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
    return {'kind': view['kind'], 'processId': capture['pid'],
            'updateId': view['updateId'], 'runtimeApplied': False}
