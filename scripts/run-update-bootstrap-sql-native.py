#!/usr/bin/env python3
"""Exact SQLite reservation timing; synthetic role history, never a live bootstrap."""
import importlib.util
from pathlib import Path
s=importlib.util.spec_from_file_location('bootstrap_sql_run',Path(__file__).with_name('run-update-lifetime-spike-native.py'))
m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
if __name__=='__main__':m.main(bootstrap_sql=True)
