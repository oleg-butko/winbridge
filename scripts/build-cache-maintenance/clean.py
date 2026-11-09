#!/usr/bin/env python3
"""Explicit manual cleanup of the same caches shown by show.py."""
import argparse
import sys
from cache_common import clean, repository

if __name__ == "__main__":
    argparse.ArgumentParser(description=__doc__).parse_args()
    try:
        clean(repository())
    except (OSError, RuntimeError, ValueError) as error:
        print(str(error), file=sys.stderr)
        sys.exit(1)
