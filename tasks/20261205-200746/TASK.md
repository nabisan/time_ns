# Move to bin_prot v0.3.0

- STATUS: CLOSED
- PRIORITY: 80
- TAGS: release

v0.2.0 derives BinShape, so every hand-written BinIo type needs a
hand-written BinShape.

0.3.0: pinned to bin_prot v0.3.0. Time and Span have shape int63; digest
2b528f4b22f08e28876ffe0239315ac2 and bytes equal Time_ns.t and
Time_ns.Span.t. A value outside the 63-bit range encodes here but the
reference reader rejects it.
