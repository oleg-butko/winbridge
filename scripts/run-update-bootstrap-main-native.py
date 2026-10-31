#!/usr/bin/env python3
"""Explicit Main32: actual Active worker bootstraps B; no installed update."""
import importlib.util
from pathlib import Path
s=importlib.util.spec_from_file_location('bootstrap_main_run',Path(__file__).with_name('run-update-service-main-native.py'))
m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
if __name__=='__main__':m.main(bootstrap=True)
