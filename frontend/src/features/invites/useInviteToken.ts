import { useEffect, useState } from "react";
import { useLocation, useNavigate } from "react-router";

/** Reads the invite token from the URL fragment, then clears it from the address bar. Returns "" when there is none. */
export function useInviteToken(): string {
  const { hash, pathname } = useLocation();
  const navigate = useNavigate();
  const found = hash.slice(1);
  const [token, setToken] = useState(found);
  if (found && found !== token) setToken(found);
  useEffect(() => {
    if (hash) void navigate(pathname, { replace: true });
  }, [hash, pathname, navigate]);
  return token;
}
