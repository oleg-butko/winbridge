#!/usr/bin/env python3
"""WinBridge read-only agent tools for a local Debian checkout."""

import argparse
import subprocess
import sys

from wb_diag import brief


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    entry = commands.add_parser('brief', help='bounded session context from Git and five documents')
    entry.add_argument('--agent', help='also include docs/agents/<number>.md')
    entry.add_argument('--peer', help='compare committed paths against origin/<branch>')
    args = parser.parse_args()
    if args.command == 'brief':
        try:
            sys.stdout.write(brief.render(args.agent, args.peer))
        except ValueError as exc:
            parser.error(str(exc))
        except (OSError, subprocess.SubprocessError):
            parser.error('Проверьте checkout, документы и локальные refs. Прочитайте исходные файлы.')


if __name__ == '__main__':
    main()
