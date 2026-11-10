#!/usr/bin/env python3
"""Run the original keeper5 session through V2 abort with authorization withheld."""
import importlib.util
from pathlib import Path

spec = importlib.util.spec_from_file_location(
    'pre_sql_session_runner', Path(__file__).with_name('run-update-service-main-native.py'))
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)

if __name__ == '__main__':
    runner.main(original_session=True, original_pre_sql=True)
