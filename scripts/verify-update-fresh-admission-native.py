#!/usr/bin/env python3
"""Readonly SQL/migration proof audit; never calls Windows or reconstructs a session."""
import argparse
import importlib.util
import json
from pathlib import Path
s=importlib.util.spec_from_file_location('fresh_sql_verify',Path(__file__).with_name('verify-update-lifetime-spike-native.py'))
m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--run-info',required=True,type=Path);p.add_argument('--source-archive',required=True,type=Path)
    a=p.parse_args();print(json.dumps(m.verify(a.run_info,a.source_archive,fresh_admission=True),indent=2))
