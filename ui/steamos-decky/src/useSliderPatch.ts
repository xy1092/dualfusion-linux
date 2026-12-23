import { useEffect, useRef, useState } from "react";
import { api, type Change, type ProfilePatch } from "./bridge";

// Each panel is keyed by active profile. Pin even its final edit to that ID:
// by the time cleanup runs, the daemon may already have switched games.
export function useSliderPatch(profileId: string, change: Change) {
  const [draft, setDraft] = useState<ProfilePatch>();
  const pending = useRef<{ patch: ProfilePatch; flush: () => void } | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => () => pending.current?.flush(), []);

  function adjust(fields: ProfilePatch) {
    const previous = pending.current?.patch;
    const patch = { ...previous, ...fields };
    if (fields.audio_to_haptics)
      patch.audio_to_haptics = { ...previous?.audio_to_haptics, ...fields.audio_to_haptics };
    for (const side of ["left_stick", "right_stick"] as const) {
      if (fields[side]) patch[side] = { ...previous?.[side], ...fields[side] };
    }
    setDraft(patch);
    clearTimeout(timer.current);
    function flush() {
      clearTimeout(timer.current);
      pending.current = null;
      void change(api.profilePatch(patch, profileId)).then(() => {
        setDraft(current => current === patch ? undefined : current);
      });
    }
    pending.current = { patch, flush };
    timer.current = setTimeout(flush, 160);
  }

  return { draft, adjust };
}
