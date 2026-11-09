#!/usr/bin/env python3
"""Show only the explicitly allowed local build caches; never delete anything."""
import argparse
import sys
from cache_common import active_processes, candidates, inspect, repository, show

if __name__ == "__main__":
    argparse.ArgumentParser(description=__doc__).parse_args()
    try:
        root = repository()
        paths = candidates(root)
        show(root, [inspect(root, path) for path in paths])
        for process in active_processes(paths):
            print("Очистка сейчас запрещена: " + process)
    except (OSError, RuntimeError, ValueError) as error:
        print(str(error), file=sys.stderr)
        sys.exit(1)
