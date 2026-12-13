"""Point d'entrée du processus local de Photo Finder."""

import argparse
import sys


def main() -> int:
    parser = argparse.ArgumentParser(description="Processus local de Photo Finder")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true", help="Vérifier le démarrage")
    mode.add_argument("--stdio", action="store_true", help="Négocier le protocole JSON sur les flux standard")
    args = parser.parse_args()

    if args.check:
        version = ".".join(map(str, sys.version_info[:3]))
        print(f"Processus local prêt (Python {version}).", file=sys.stderr)
    elif args.stdio:
        from . import stdio

        return stdio.run()
    else:
        parser.print_help(file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
