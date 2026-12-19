import { useEffect, useMemo, useRef } from "react";

/**
 * Tells when a read that a person began by its button has ended by itself:
 * come to its end, or been refused before it began. A read they stopped is no
 * news to them, and neither is one that runs as a part of another - the
 * configuration a check reads first, say.
 */
export function useReadEnd(snapshot: { state: string }, onEnd: () => void) {
  const begun = useRef(false);
  const tell = useRef(onEnd);
  useEffect(() => {
    tell.current = onEnd;
  });
  useEffect(() => {
    if (!begun.current || snapshot.state === "RUNNING") return;
    begun.current = false;
    tell.current();
  }, [snapshot]);
  return useMemo(
    () => ({
      begin: () => {
        begun.current = true;
      },
      stop: () => {
        begun.current = false;
      },
    }),
    [],
  );
}
