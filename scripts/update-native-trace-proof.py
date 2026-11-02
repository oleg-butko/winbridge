"""Bounded public native trace parsing. No filesystem/process access or grants."""
import json

MAX_TRACE_BYTES = 8*1024*1024
FORBIDDEN = {'token', 'nonce', 'permit', 'startupPermit', 'writeGrant', 'authorityId',
             'authority_id', 'canInstall', 'canActivate', 'canCommit', 'canConnect', 'canAdopt'}


def need(condition, message):
    if not condition:
        raise ValueError(message)


def parse_json(raw):
    need(type(raw) is bytes and len(raw) <= MAX_TRACE_BYTES, 'Bounded trace bytes required')
    def pairs(entries):
        result = {}
        for key, value in entries:
            need(key not in result, 'Duplicate trace field: '+key)
            need(key not in FORBIDDEN, 'Private material or invented grant in public trace: '+key)
            result[key] = value
        return result
    def reject_number(_):
        raise ValueError('Native trace contracts use integers; nonfinite/float rejected')
    value = json.loads(raw.decode('utf-8-sig'), object_pairs_hook=pairs,
                       parse_float=reject_number, parse_constant=reject_number)
    need(type(value) is dict, 'Native trace must be a JSON object')
    return value


def read_json(files, name):
    return parse_json(files[name])


def read_text(files, name):
    raw = files[name]
    need(type(raw) is bytes and len(raw) <= MAX_TRACE_BYTES, 'Missing/bounded native log: '+name)
    return raw.decode('utf-8-sig')
