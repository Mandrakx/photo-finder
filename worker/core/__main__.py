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
    model = parser.add_mutually_exclusive_group()
    model.add_argument("--rt-detr", type=UUID, nargs="+", metavar="JETON",
                       help="Détecter les objets sur un ou deux dérivés préparés")
    model.add_argument("--qualify-rt-detr", type=UUID, nargs="+", metavar="JETON",
                       help="Qualifier RT-DETR et renvoyer les détections brutes")
    model.add_argument("--rt-detr-preview", nargs=2, metavar=("JETON", "OCTETS"),
                       help="Détecter les objets d'un aperçu JPEG reçu sur stdin")
    model.add_argument("--siglip2", action="store_true", help="Encoder les requêtes françaises")
    model.add_argument("--siglip2-preview", nargs=2, metavar=("JETON", "OCTETS"),
                       help="Encoder aussi un aperçu JPEG reçu sur stdin")
    model.add_argument("--yunet-preview", nargs=2, metavar=("JETON", "OCTETS"),
                       help="Détecter les visages d'un aperçu JPEG reçu sur stdin (CPU)")
    model.add_argument("--scrfd-preview", nargs=2, metavar=("JETON", "OCTETS"),
                       help="Détecter les visages avec le modèle SCRFD local (CPU)")
    model.add_argument("--sface-preview", nargs=2, metavar=("JETON", "OCTETS"),
                       help="Encoder les cadres YuNet d'un aperçu JPEG reçu sur stdin (CPU)")
    model.add_argument("--arcface-preview", nargs=2, metavar=("JETON", "OCTETS"),
                       help="Encoder les cadres d'un aperçu avec le modèle ArcFace local (CPU)")
    args = parser.parse_args()
    preview_options = {
        "--rt-detr-preview": args.rt_detr_preview,
        "--siglip2-preview": args.siglip2_preview,
        "--yunet-preview": args.yunet_preview,
        "--scrfd-preview": args.scrfd_preview,
        "--sface-preview": args.sface_preview,
        "--arcface-preview": args.arcface_preview,
    }
    option = next((name for name, value in preview_options.items() if value), None)
    if option:
        if not args.stdio:
            parser.error(f"{option} exige --stdio")
        token, size = preview_options[option]
        try:
            token, size = str(UUID(token)), int(size)
        except ValueError:
            parser.error("Jeton ou longueur d'aperçu invalide")

        if args.rt_detr_preview:
            from objects.stdio_detector import serve_preview

            return serve_preview(token, size)

        if args.sface_preview:
            from faces.stdio_encoder import serve_preview

            return serve_preview(token, size)

        if args.arcface_preview:
            try:
                from faces.stdio_arcface import serve_preview
            except ModuleNotFoundError as error:
                if error.name not in ("faces", "faces.stdio_arcface"):
                    raise
                print("Module ArcFace facultatif absent du runtime.", file=sys.stderr)
                return 2
            return serve_preview(token, size)

        if args.scrfd_preview:
            try:
                from faces.stdio_scrfd import serve_preview
            except ModuleNotFoundError as error:
                if error.name not in ("faces", "faces.stdio_scrfd"):
                    raise
                print("Module SCRFD facultatif absent du runtime.", file=sys.stderr)
                return 2
            return serve_preview(token, size)

        if args.yunet_preview:
            from faces.stdio_detector import serve_preview

            return serve_preview(token, size)

        from semantic.stdio_encoder import serve_encoder

        return serve_encoder(token, size)

    if args.siglip2:
        if not args.stdio:
            parser.error("--siglip2 exige --stdio")

        from semantic.stdio_encoder import serve_encoder

        return serve_encoder()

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
