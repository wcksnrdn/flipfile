"""Builds the Core ML model behind Photo > Tools > Extend (src-tauri/src/convert/extend.rs):

- lama.mlmodelc (99 MB): big-lama (LaMa, "Resolution-robust Large Mask Inpainting with
  Fourier Convolutions", Samsung Research), which paints the masked part of a 512 x 512
  picture from the rest. Extend grows a photo's canvas a step at a time and lets it paint
  the new edges. Float16, on the GPU and the CPU (0.2 s on an M1 Pro); in float16 it
  differs from PyTorch by under 1% on average.

Windows and Linux use the ONNX export of the same model published by Carve
(huggingface.co/Carve/LaMa-ONNX, lama_fp32.onnx, Apache-2.0), unchanged: it matches
PyTorch to 1e-5. Its float16 conversion breaks the Fourier units, so it stays float32.

The source is the TorchScript export of big-lama that IOPaint publishes
(github.com/Sanster/models, add_big_lama/big-lama.pt). TorchScript is a graph of tensor
operations, not a pickle: loading it runs no Python code from the file. Coremltools
can't give it a flexible size (its FFTs need fixed shapes), so it reads 512 x 512 and
flipfile pads smaller canvases with masked pixels. Licence: Apache-2.0, Copyright 2021
Samsung Research; see src-tauri/models/LICENSES.md.

    python3.11 -m venv venv && ./venv/bin/pip install torch==2.7.0 coremltools==9.0 numpy
    curl -LO https://github.com/Sanster/models/releases/download/add_big_lama/big-lama.pt
    # sha256 344c77bbcb158f17dd143070d1e789f38a66c04202311ae3a258ef66667a9ea9
    ./venv/bin/python lama.py ../../src-tauri/models
"""

import hashlib
import sys
from pathlib import Path

import coremltools as ct
import numpy as np
import torch

from convert import save

SIDE = 512
SOURCE_SHA256 = "344c77bbcb158f17dd143070d1e789f38a66c04202311ae3a258ef66667a9ea9"


def main(out_dir: Path):
    source = Path("big-lama.pt")
    if hashlib.sha256(source.read_bytes()).hexdigest() != SOURCE_SHA256:
        sys.exit("big-lama.pt is not the expected file")
    net = torch.jit.load(str(source), map_location="cpu").eval()

    # An example with a real mask: the left quarter to paint
    image = torch.rand(1, 3, SIDE, SIDE)
    mask = torch.zeros(1, 1, SIDE, SIDE)
    mask[..., : SIDE // 4] = 1
    with torch.no_grad():
        traced = torch.jit.trace(net, (image, mask), check_trace=False)
        expected = net(image, mask).numpy()

    model = ct.convert(
        traced,
        inputs=[ct.TensorType(name="image", shape=(1, 3, SIDE, SIDE)), ct.TensorType(name="mask", shape=(1, 1, SIDE, SIDE))],
        outputs=[ct.TensorType(name="inpainted")],
        minimum_deployment_target=ct.target.macOS13,
        compute_precision=ct.precision.FLOAT16,
    )
    model.short_description = "big-lama: paints the masked part (mask 1) of a 512 x 512 picture, 0 to 1 in and out"
    model.license = "Apache-2.0, LaMa by Samsung Research"
    out_dir.mkdir(parents=True, exist_ok=True)
    target = save(model, out_dir, "lama")

    got = ct.models.CompiledMLModel(str(target), compute_units=ct.ComputeUnit.CPU_AND_GPU).predict(
        {"image": image.numpy(), "mask": mask.numpy()}
    )["inpainted"]
    painted = mask.numpy()[0, 0] > 0
    print(f"{target.name}: mean difference from PyTorch where painted {np.abs(got - expected)[..., painted].mean():.4f}")


if __name__ == "__main__":
    main(Path(sys.argv[1] if len(sys.argv) > 1 else "."))
