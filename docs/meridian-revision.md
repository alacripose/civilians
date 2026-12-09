# Brass Meridian revision

CIVILIANS is a standalone side project in the Brass Meridian universe. The work in this
repository was written against Brass Meridian at this revision:

```
ba01b7b0ae037f5bff465bb3bba769a30bb7b198
```

That revision is read-only reference. Nothing in this repository imports from, patches,
or writes to the Brass Meridian tree; the lineage is the setting, the naming, and the
look of the blockout.

What came from it:

- the world model — solid boxes, a vertical capsule that slides along faces, no nav graph
- the process — one Rust core compiled to wasm, a three.js page that draws the core's own
  brush list instead of keeping a second copy of the geometry
- the place — an underground industrial institution, brass and concrete

What did not: gameplay, civilians, AI, audio, art assets. See the "What it does not do"
section of the top-level `README.md`.
