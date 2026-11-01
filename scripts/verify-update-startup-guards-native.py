#!/usr/bin/env python3
"""Readonly Windows startup file/scope guard audit; no live startup claim."""
import argparse,importlib.util,json
from pathlib import Path
s=importlib.util.spec_from_file_location('guards_verify',Path(__file__).with_name('verify-update-lifetime-spike-native.py'))
m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--run-info',required=True,type=Path);p.add_argument('--source-archive',required=True,type=Path)
    a=p.parse_args();print(json.dumps(m.verify(a.run_info,a.source_archive,startup_guards=True),indent=2))
