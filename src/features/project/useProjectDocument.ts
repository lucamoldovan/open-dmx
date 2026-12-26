import { useCallback, useRef, useState } from "react";
import type { Project } from "../../types";

export type ProjectRevision = number;

/**
 * Owns the active project snapshot, dirty flag and monotonically increasing
 * revision. Async feature operations must commit only against the revision
 * they validated.
 */
export function useProjectDocument() {
  const [project, setProject] = useState<Project | null>(null);
  const [dirty, setDirty] = useState(false);
  const revisionRef = useRef<ProjectRevision>(0);

  const getRevision = useCallback(() => revisionRef.current, []);
  const updateProject = useCallback((next: Project) => {
    revisionRef.current += 1;
    setProject(next);
    setDirty(true);
  }, []);
  const replaceProject = useCallback((next: Project, markDirty = false) => {
    revisionRef.current += 1;
    setProject(next);
    setDirty(markDirty);
  }, []);
  const markSaved = useCallback((next: Project) => {
    revisionRef.current += 1;
    setProject(next);
    setDirty(false);
  }, []);

  return { project, dirty, getRevision, updateProject, replaceProject, markSaved };
}
