# PDF security

See SEC-004/006/011. Reject oversized files, non-PDF signatures, known active content. Stage imports, hash preserved source, use separate worker, reduced environment, timeout and bounded diagnostics. PDFium explicit trusted binary; no automatic download. Never discard unreadable pages silently. Original pages are preserved in export, not certified sanitized. No actual OS sandbox/hard RAM quota. Use trusted input and sandbox at OS boundary until further validation; review CVEs and fuzz parsers.
