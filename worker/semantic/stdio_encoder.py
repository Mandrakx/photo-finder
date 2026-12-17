"""Worker SigLIP 2 avec les graphes FP32 qualifiés sous Windows."""

import hashlib
import sys
from pathlib import Path

from core.inference import ItemFailure
from core.preview import read_preview, receive_preview
from core.stdio import serve


MODEL_ID = "siglip2"
REVISION = "75de2d55ec2d0b4efc50b3e9ad70dba96a7b2fa2"
PROVIDER = "CPUExecutionProvider"
ARTIFACTS = {
    "pixel_values.onnx": "37ec3aebbc791f1d65022796719a1202a5d87a09f5f96b015079894947bc0615",
    "input_ids.onnx": "7a12dde4eec97824d3063625fce30bbafd3479eddc28e6196fdbe8c2111a06b1",
    "tokenizer.json": "cb9140fae3ac5122c972d37adf83e1248471a38147ad76f8215c8872c6fd8322",
}


class SiglipEncoder:
    models = ((MODEL_ID, REVISION),)
    devices = (PROVIDER,)

    def __init__(self, model_dir, previews):
        import onnxruntime as ort
        from .encode_texts import load_tokenizer

        files = ARTIFACTS if previews else ("input_ids.onnx", "tokenizer.json")
        for name in files:
            with (model_dir / name).open("rb") as stream:
                if hashlib.file_digest(stream, "sha256").hexdigest() != ARTIFACTS[name]:
                    raise ValueError("Empreinte d'un artefact SigLIP 2 inattendue.")

        ort.disable_telemetry_events()
        options = ort.SessionOptions()
        options.intra_op_num_threads = 2
        options.graph_optimization_level = ort.GraphOptimizationLevel.ORT_ENABLE_ALL

        def session(name):
            encoder = ort.InferenceSession(str(model_dir / name), options, providers=[PROVIDER])
            encoder.disable_fallback()
            if encoder.get_providers() != [PROVIDER]:
                raise RuntimeError("Fournisseur SigLIP 2 inattendu.")
            return encoder

        self.previews = previews
        self.vision = session("pixel_values.onnx") if previews else None
        self.text = session("input_ids.onnx")
        self.tokenizer = load_tokenizer(model_dir / "tokenizer.json")

    def batch_limit(self, model, model_version):
        return 1

    def infer_batch(self, model, model_version, items):
        from .vector_payload import vector_payload

        (item,) = items
        image = self.previews.get(item.input_ref)
        if image is not None:
            from .encode_images import encode_image

            encoded = encode_image(image, self.vision, model, model_version)
        elif item.text and item.text.strip():
            from .encode_texts import TextLengthError, encode_text

            try:
                encoded = encode_text(item.text, self.text, self.tokenizer, model, model_version)
            except TextLengthError:
                return {item.item_id: ItemFailure.INVALID}
        else:
            return {item.item_id: ItemFailure.INVALID}
        return {item.item_id: vector_payload(encoded)}


def serve_encoder(token=None, size=0):
    source = sys.stdin.buffer
    model_dir = Path(__file__).resolve().parents[2] / "siglip2"
    try:
        previews = {token: read_preview(receive_preview(source, size))} if token else {}
        backend = SiglipEncoder(model_dir, previews)
    except Exception:
        print("Impossible d'initialiser le worker SigLIP 2.", file=sys.stderr)
        return 2
    return serve(source, sys.stdout.buffer, sys.stderr, backend=backend)
