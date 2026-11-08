#!/usr/bin/env python3
"""Direct original keeper closing / normal CLI exit component gate."""
import importlib.util
from pathlib import Path
s=importlib.util.spec_from_file_location('closing_runner',Path(__file__).with_name('run-update-lifetime-spike-native.py'))
m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
if __name__=='__main__':m.main(bridge_closing=True)
