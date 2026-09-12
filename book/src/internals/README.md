# Internals

The implementation keeps syntax adapters separate from the structural model and
runtime document validation.

- [Loading and Validation](loading.md) follows data from source files to `Store`.
- [Parser Adapters](adapters.md) describes the extension boundary for new formats.
- [Compile-Time Model](model.md) describes schema metadata and static checks.
- [Incremental Source Stores](incremental.md) describes the staged project-index
  and immutable archive migration.
