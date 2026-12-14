import { applyChanges, LIBRARY, readCard, removeCompanions, type ApplyProgress, type CardState } from './card';
import { openSession, type CardSession } from './cardSession';
import type { InstallPlan } from './installPlan';

// A replacement card with a different report needs a new selection.
function checkTarget(before: CardState, after: CardState) {
  if (before.name !== after.name || before.report?.target !== after.report?.target ||
      (before.isCardRoot && !after.isCardRoot)) {
    throw new DOMException('Card changed', 'NotFoundError');
  }
}

/** Rescan before a retry. A partially written loader must not suppress first-install ModeSet files. */
export async function rescanInstall(
  original: CardSession,
  known: Parameters<typeof openSession>[1],
  interrupted: ReadonlySet<string>,
) {
  const next = await openSession(original.root, known, original.family);
  checkTarget(original.state, next.state);
  // Completed files can disappear from the new plan, e.g. an already saved shutdown image.
  await removeCompanions(original.root, [...interrupted]);
  if (original.state.install === 'none') next.state.install = 'none';
  return next;
}

export async function executeInstall(
  plan: InstallPlan,
  progress: (value: ApplyProgress) => void,
  interrupted: Set<string>,
) {
  const { session, files, library, known } = plan;
  checkTarget(session.state, await readCard(session.root));
  for (const file of files) interrupted.add(file.path);
  for (const file of library.add) interrupted.add(`${LIBRARY}/${file.path}`);
  await applyChanges(session.root, session.state, files, library, progress);
  const next = await openSession(session.root, known, session.family);
  interrupted.clear();
  return { ...next, written: true };
}
