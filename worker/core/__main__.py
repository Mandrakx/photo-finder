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
    detector = parser.add_mutually_exclusive_group()
    detector.add_argument("--rt-detr", type=UUID, nargs="+", metavar="JETON",
                          help="Détecter les objets sur un ou deux dérivés préparés")
    detector.add_argument("--qualify-rt-detr", type=UUID, nargs="+", metavar="JETON",
                          help="Qualifier RT-DETR et renvoyer les détections brutes")
    detector.add_argument("--rt-detr-preview", nargs=2, metavar=("JETON", "OCTETS"),
                          help="Détecter les objets d'un aperçu JPEG reçu sur stdin")
    args = parser.parse_args()
    if args.rt_detr_preview:
        if not args.stdio:
            parser.error("--rt-detr-preview exige --stdio")
        token, size = args.rt_detr_preview
        try:
            token, size = str(UUID(token)), int(size)
        except ValueError:
            parser.error("Jeton ou longueur d'aperçu invalide")

        from objects.stdio_detector import serve_preview

        return serve_preview(token, size)

    tokens = args.rt_detr or args.qualify_rt_detr
    if tokens and not args.stdio:
        option = "--rt-detr" if args.rt_detr else "--qualify-rt-detr"
        parser.error(f"{option} exige --stdio")

    if tokens and (len(tokens) > 2 or len(set(tokens)) != len(tokens)):
        parser.error("Fournir au plus deux jetons distincts.")

    if args.check:
        version = ".".join(map(str, sys.version_info[:3]))
        print(f"Processus local prêt (Python {version}).", file=sys.stderr)
    elif args.stdio:
        from . import stdio

        if tokens:
            from objects.stdio_detector import serve_prepared

            return serve_prepared([str(token) for token in tokens], raw_detections=args.qualify_rt_detr is not None)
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
