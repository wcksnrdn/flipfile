import { useEffect, useState } from "react";
import { applyLook, loadLook, saveLook } from "../lib/look";

/** The glass look (Ring Workshop), applied as it changes and remembered */
export function useLook() {
  const [look, setLook] = useState(loadLook);

  useEffect(() => {
    applyLook(look);
    saveLook(look);
  }, [look]);

  return [look, setLook] as const;
}
