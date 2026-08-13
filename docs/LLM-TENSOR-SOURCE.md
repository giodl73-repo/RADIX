# SmolLM2 Tensor Source Record

The first real-tensor Squarebit experiment uses
[HuggingFaceTB/SmolLM2-135M](https://huggingface.co/HuggingFaceTB/SmolLM2-135M),
a trained Llama-family text-generation model released under Apache-2.0. The
hosted model card identifies the model and its intended Transformers usage; the
frozen safetensors object is 269 MB with SHA-256
`80521b40281d6ce74e35c9282c22539e75aa0ac8578892b2a59955ef78d55da1`
([model file](https://huggingface.co/HuggingFaceTB/SmolLM2-135M/blob/main/model.safetensors)).

The experiment pins repository revision
`93efa2f097d58c2a74874c7e644dbc9b0cee75a2`. Its configuration declares BF16
weights, hidden size 576, intermediate size 1536, 30 layers, nine attention
heads, and three key/value heads. Only the tensor sample frozen in
`specs/LLM-TENSOR-FIT.md` is analyzed.

The downloaded file belongs in `target/research/smollm2-135m/`, which is
ignored by Git. Aggregate reports may be retained only when they include the
revision, file digest, exact tensor names, shapes, dtype, group sizes, and
selection ordinals. No raw or reconstructed model weights are committed.

This source record supports provenance and licensing statements. It does not
endorse the model's quality, representativeness of larger LLMs, or suitability
for any deployment.
