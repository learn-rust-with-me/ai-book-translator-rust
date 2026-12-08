# OAuth

External authorization server, RFC 7662 introspection and RFC 9728 metadata. HTTPS, no redirects, no token passthrough. Verify active, iss, sub, aud, exp, nbf (if present), and books:translate scope. Pending resource fails closed. First discovered resource is pinned until restart. Authorization code, PKCE, redirect registration, discovery and actual token minting are the external IdP/client responsibility. Test all failure modes and a valid token before exposing real books.
