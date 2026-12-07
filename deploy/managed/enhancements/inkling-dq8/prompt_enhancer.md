# Prompt Enhancer: Inkling 2 Mini NVFP4-q8 (DQ8) (inkling-dq8)

Apply the following verified operating rules for this checkpoint:

- [QWEN4-SAMPLING-PP0] Use temperature=0.6, top_p=0.95, top_k=20, and presence_penalty=0.0 for Qwen4-35B-A3B and Inkling-2-Mini coding runs on Basalt. Do not apply nonzero presence_penalty on repetitive XML, Rust, or schema-heavy code, and do not use Model Card temperature=1.0 for precision-sensitive regex or Typst syntax tasks.
- [QWEN4-SELF-FIX-2R] Enable --self-tests with up to 2 guarded self_fix rounds in generic_harness.py when targeting 100% pass rates on multi-file coding suites. Stop early on self-test PASS or NO_CHANGES_NEEDED and revert any patch that breaks the baseline smoke check.
- [INKLING-UNBOUND31-DF2] Do not replace base Inkling-2-Mini NVFP4-q8 with Unbound-v3.1 DFlash2 for strict EN-16931 XML or Rust coding pipelines. Reserve Unbound-v3.1 DFlash2 for workflows that explicitly require an uncensored Inkling checkpoint.
