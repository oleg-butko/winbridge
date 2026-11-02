#!/usr/bin/env python3
"""Readonly Main33: three source archives, two real cycles, separate v19 refusal."""
import importlib.util
from pathlib import Path

s=importlib.util.spec_from_file_location('two_generations_verifier',Path(__file__).with_name('verify-update-service-main-native.py'))
m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
if __name__ == '__main__':
    m.main(two_generations=True)
