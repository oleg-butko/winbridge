#!/usr/bin/env python3
"""Readonly Main32: first actual workflow/keeper + next bootstrap, not two workflows."""
import importlib.util
from pathlib import Path
s=importlib.util.spec_from_file_location('bootstrap_main_verify',Path(__file__).with_name('verify-update-service-main-native.py'))
m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
if __name__=='__main__':m.main(bootstrap=True)
