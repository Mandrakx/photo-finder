"""Point d'entrée du processus local de Photo Finder."""

import argparse
import sys
from uuid import UUID


def main() -> int:
    parser = argparse.ArgumentParser(description="Processus local de Photo Finder")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true", help="Vérifier le démarrage")
    mode.add_argument("--stdio", action="store_true", help="Négocier le protocole JSON sur les flux standard")
    mode.add_argument("--diagnose-cuda", action="store_true", help="Vérifier les capacités CUDA")
    parser.add_argument("--qualify-rt-detr", type=UUID, nargs="+", metavar="JETON",
                        help="Qualifier RT-DETR sur un ou deux dérivés préparés pour cette session")
    args = parser.parse_args()
    if args.qualify_rt_detr is not None and not args.stdio:
        parser.error("--qualify-rt-detr exige --stdio")

    if args.qualify_rt_detr and (len(args.qualify_rt_detr) > 2
                                 or len(set(args.qualify_rt_detr)) != len(args.qualify_rt_detr)):
        parser.error("Fournir au plus deux jetons distincts.")

    if args.check:
        version = ".".join(map(str, sys.version_info[:3]))
        print(f"Processus local prêt (Python {version}).", file=sys.stderr)
    elif args.stdio:
        from . import stdio

        if args.qualify_rt_detr is not None:
            from objects.stdio_detector import serve_prepared

            return serve_prepared([str(token) for token in args.qualify_rt_detr])
        return stdio.run()
    elif args.diagnose_cuda:
        import json

        from .cuda_diagnostics import diagnose_cuda

        print(json.dumps(diagnose_cuda(), ensure_ascii=True))
    else:
        parser.print_help(file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
