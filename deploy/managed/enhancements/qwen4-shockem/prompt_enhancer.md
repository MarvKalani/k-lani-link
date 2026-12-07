# Prompt Enhancer: Qwen4-35B-A3B-Uncensored-NVFP4 (Shockem) (qwen4-shockem)

Apply the following verified operating rules for this checkpoint:

- [QWEN4-UNCENSORED-GAP] Do not substitute Shockem/Qwen4-35B-A3B-Uncensored-NVFP4 for Qwen4-35B-A3B-NVFP4-DFlash2 on strict Rust or EN-16931 XML coding tasks. Restrict uncensored variants to workflows that explicitly require reduced refusals.
- [QWEN4-UNCENSORED-PI-Q8DENSE] Use base Qwen4-35B-A3B-NVFP4-DFlash2 as the default coding checkpoint in k-lani-link. When an uncensored Qwen4 checkpoint is required, select fritskarl/Qwen4-35B-A3B-Uncensored-pi-NVFP4 first (highest score and fastest turnaround) over Q8Dense-DFlash2 and Shockem.
