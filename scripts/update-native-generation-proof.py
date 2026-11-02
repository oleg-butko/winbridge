"""Explicit reader selection; saved data never chooses its own validation mode."""
from enum import Enum
import re
import uuid


class Generation(Enum):
    FIRST = 'first'
    SECOND = 'second'


def select(proof, generation):
    if type(generation) is not Generation:
        raise ValueError('Select an explicit native generation; no inferred mode')
    first, = proof['cases']
    if generation is Generation.FIRST:
        return first, proof['target'], None
    case = first['secondWorkflow']
    scope = case['activationLifetime']['record']['command']['binding']['updateId']
    if type(scope) is not str or str(uuid.UUID(scope)) != scope:
        raise ValueError('Second effect scope must be the canonical update ID')
    return case, proof['secondTarget'], scope


def effect_file(scope, legacy):
    if not re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9._-]*', legacy) or legacy.endswith('.'):
        raise ValueError('Effect marker must be a single fixture filename')
    if scope is None:
        return legacy
    if type(scope) is not str or str(uuid.UUID(scope)) != scope:
        raise ValueError('Invalid explicit effect scope')
    stem, dot, extension = legacy.rpartition('.')
    return f'{stem}-{scope}.{extension}' if dot else f'{legacy}-{scope}'


def effect_key(scope, legacy):
    if scope is None:
        return legacy
    # Validate the same scope without using a file path as execution input.
    effect_file(scope, 'scope')
    return f'{legacy}-{scope}'
