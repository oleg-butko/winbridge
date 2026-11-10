#!/usr/bin/env python3
"""Explicit genuine V1 admission/owner7 closing then SAME V2 claim8 fixture."""
import importlib.util
from pathlib import Path
spec=importlib.util.spec_from_file_location('admitted_session_runner',Path(__file__).with_name('run-update-service-main-native.py'))
module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
if __name__=='__main__':module.main(original_session=True,original_admitted=True)
