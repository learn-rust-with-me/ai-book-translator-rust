# MCP security

See SEC-002/003/005/013/014. Guard before parsing JSON. Loopback local mode only diagnostic; remote data requires OAuth. Schema whitelist and exact book_key, book_id, lease_token. Limit request 512 KiB, global bucket 24 burst and 2/sec, 8 concurrent requests/2 tool tasks. Document input is data, not commands. No arbitrary URLs, SQL, paths or shell tools. The OAuth owner has access across the selected library; UI selection is not an ACL. Compatibility with ChatGPT must be tested.
