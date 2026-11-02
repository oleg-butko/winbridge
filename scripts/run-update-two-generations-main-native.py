#!/usr/bin/env python3
"""Main33: two isolated native cycles and a disjoint production-v19 refusal."""
import importlib.util
from pathlib import Path

s=importlib.util.spec_from_file_location('two_generations_runner',Path(__file__).with_name('run-update-service-main-native.py'))
m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
if __name__ == '__main__':
    m.main(two_generations=True)
