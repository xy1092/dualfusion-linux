import { useEffect, useRef, useState } from "react";
import { api, type Change, type ProfilePatch } from "./bridge";

export function useSliderPatch(profileId: string, change: Change) {
  const [draft, setDraft] = useState<ProfilePatch>();
  const pending = useRef<ProfilePatch>({});
  const timer = useRef<number | undefined>(undefined);

  useEffect(() => {
    setDraft(undefined);
    pending.current = {};
    window.clearTimeout(timer.current);
  }, [profileId]);

  useEffect(() => () => window.clearTimeout(timer.current), []);

  function adjust(patch: ProfilePatch) {
    const merged: ProfilePatch = {
      ...pending.current,
      ...patch,
      audio_to_haptics: patch.audio_to_haptics
        ? { ...pending.current.audio_to_haptics, ...patch.audio_to_haptics }
        : pending.current.audio_to_haptics,
    };
    pending.current = merged;
    setDraft(merged);
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(async () => {
      const toSend = pending.current;
      pending.current = {};
      await change(api.profilePatch(toSend, profileId));
      setDraft(undefined);
    }, 140);
  }

  return { draft, adjust };
}
