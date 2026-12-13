"""Point d'entrée du processus local de Photo Finder."""

import argparse
import sys


def main() -> None:
    parser = argparse.ArgumentParser(description="Processus local de Photo Finder")
    parser.add_argument("--check", action="store_true", help="Vérifier le démarrage")
    args = parser.parse_args()

    if args.check:
        version = ".".join(map(str, sys.version_info[:3]))
        print(f"Processus local prêt (Python {version}).", file=sys.stderr)
    else:
        parser.print_help(file=sys.stderr)


if __name__ == "__main__":
    main()
