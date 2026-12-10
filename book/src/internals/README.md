# Internals

The implementation keeps syntax adapters separate from the structural model and
runtime document validation.

- [Loading and Validation](loading.md) follows data from source files to `Store`.
- [Parser Adapters](adapters.md) describes the extension boundary for new formats.
- [Model Metadata](model.md) describes the static schema and its consistency tests.
- [Incremental Source Stores](incremental.md) sketches a possible storage design.
