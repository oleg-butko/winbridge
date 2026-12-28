import { useRef, useState } from "react";

// A fresh token also distinguishes A → B → A while an old request is in flight.
export function useRecordSelection<T>(initial: T) {
  const [token, setToken] = useState({ value: initial });
  const latest = useRef(token);
  function select(value: T) {
    latest.current = { value };
    setToken(latest.current);
  }
  return { value: token.value, token, select, isCurrent: () => latest.current === token };
}
