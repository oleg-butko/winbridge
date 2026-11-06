#!/usr/bin/env python3
"""Explicit SQL migration/admission and actual retained SDK25 readonly refusal."""
import importlib.util
from pathlib import Path
s=importlib.util.spec_from_file_location('fresh_sql_run',Path(__file__).with_name('run-update-lifetime-spike-native.py'))
m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
if __name__=='__main__':m.main(fresh_admission=True)
