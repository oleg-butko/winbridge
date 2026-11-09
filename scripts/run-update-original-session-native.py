#!/usr/bin/env python3
"""Explicit SDK25 original session / validation child26 first scenario only."""
import importlib.util
from pathlib import Path

spec=importlib.util.spec_from_file_location('original_session_runner',Path(__file__).with_name('run-update-service-main-native.py'))
module=importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
if __name__=='__main__':
    module.main(original_session=True)
