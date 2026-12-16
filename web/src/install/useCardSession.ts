import { executeInstall } from '../installExecutor';
import { useRef, useState } from 'react';
import { trackCardUninstall, trackCardWrite, trackDownloadError, trackScriptsOff } from '../analytics';
import {
  pickCard,
  planChanges,
  removeGrkit,
  removeModesetFiles,
  writeFiles,
  type CardChanges,
  type CardDirectory,
} from '../card';
import { allowCard, forgetLastCard, saveLastCard } from '../cardStore';
import { changedOnCard, openSession, withFamily, type CardSession } from '../cardSession';
import { PREVIEW_TARGET, type Camera } from '../cameras';
import { loadCatalog, type ImportedEffect } from '../catalog';
import type { CardMessage, CardTask, InstallMode } from '../components/CardPanel';
import { importsForCamera } from '../import/native';
import { guideLanguage, STRINGS, type Language, type Strings } from '../i18n';
import { prefetchPackage, scriptsOffCardFiles } from '../package';
import type { CoverScheme, Customizations } from '../packageCovers';
import { familyOf, type Family } from '../recipes';
import { pictureChange, type PictureChoice } from '../shutdownPicture';
import { adoptImports, type ImportLibrary } from './imports';
import { prepareCardWrite } from './cardWorkflow';
import { packageErrorText, packageProblem } from './usePackageBuild';
import { initialMode, saveMode } from './storage';
import type { PackageInput } from './packageBuild';
import type { ModulePlan } from '../modules';
import type { RecipeLibrary } from '../recipeLibrary';

const errorName = (error: unknown) => (error as { name?: string } | null)?.name;

/**
 * The lines of a failed card task. `partial` tells that the task wrote GRKit files, so the card may
 * hold a part of them and should not go into the camera yet.
 */
function cardErrorLines(error: unknown, t: Strings, partial: boolean): string[] {
  switch (errorName(error)) {
    case 'NoModificationAllowedError':
      return [t.cardLocked];
    case 'NotAllowedError':
    case 'SecurityError':
      return [t.cardPermission];
  }
  const reason =
    errorName(error) === 'QuotaExceededError'
      ? t.cardFull
      : errorName(error) === 'NotFoundError'
        ? t.cardGone
        : t.cardWriteError;
  return [reason, partial ? t.cardPartial : t.cardTryAgain];
}

interface CardOptions {
  initialCard: CardDirectory | null;
  camera: Camera;
  language: Language;
  appBrowser: boolean;
  plan: ModulePlan;
  imported: readonly ImportedEffect[];
  importLibrary: ImportLibrary;
  recipeLibrary: RecipeLibrary;
  resetBuild: () => void;
  adoptCard: (session: CardSession) => Camera;
  packageInput: (targets: readonly string[]) => PackageInput;
}

/** The card, its outstanding tasks and interrupted paths belong to one connection. */
export function useCardSession({
  initialCard, camera, language, appBrowser, plan, imported, importLibrary,
  recipeLibrary, resetBuild, adoptCard, packageInput,
}: CardOptions) {
  const { customizations, scheme, allImported } = importLibrary;
  const family = familyOf(camera.key);
  const targets = camera.support?.targets;
  const t = STRINGS[language];
  const [mode, setMode] = useState<InstallMode>(initialMode);
  // The connected SD card. The page changes it only when the user confirms the changes.
  const [card, setCard] = useState<CardSession | null>(null);
  const [lastCard, setLastCard] = useState<CardDirectory | null>(initialCard);
  const [cardTask, setCardTask] = useState<CardTask>({ kind: 'idle' });
  const [connectMessage, setConnectMessage] = useState<CardMessage>(null);
  const [applyMessage, setApplyMessage] = useState<CardMessage>(null);
  const [removeMessage, setRemoveMessage] = useState<CardMessage>(null);
  // The section whose action runs, so that only it shows the progress.
  const [taskArea, setTaskArea] = useState<'apply' | 'remove'>('apply');
  // A newer connection makes the result of an older card task stale.
  const cardRun = useRef(0);
  const retryRun = useRef<{ run: number; paths: Set<string> } | null>(null);
  // Film looks on the card whose file differs from what a write puts there (`changedOnCard`).
  const [cardUpdates, setCardUpdates] = useState<ReadonlySet<string>>(() => new Set());
  /** The shutdown picture that the user made on this page, or its removal from the card. */
  const [picture, setPicture] = useState<PictureChoice>(null);
  const cardUpdateRun = useRef(0);
  // Two camera lines can share the same card. Switching back can finish
  // immediately while the previous line is still decoding its recipes.
  const recipeRun = useRef(0);

  /** Reads the recipes of the card `session` again for the camera line `of`. */
  async function readCardRecipes(session: CardSession, of: Family) {
    const run = cardRun.current;
    const request = ++recipeRun.current;
    const next = await withFamily(session, of);
    if (run !== cardRun.current || request !== recipeRun.current) return;
    setCard((current) => (current === session ? next : current));
    if (next.recipes) recipeLibrary.adoptCard(of, next.recipes);
  }

  /**
   * Recomputes which film looks on the card a write changes. The state of this render can be
   * older than a change that the caller just made, so the caller gives the new customizations,
   * scheme or imports.
   * A newer call makes the result of an older one stale.
   */
  async function refreshCardUpdates(
    session: CardSession | null,
    {
      customs = customizations,
      cover = scheme,
      imports = imported,
    }: { customs?: Customizations; cover?: CoverScheme; imports?: readonly ImportedEffect[] } = {},
  ) {
    const run = ++cardUpdateRun.current;
    if (!session) {
      setCardUpdates(new Set());
      return;
    }
    try {
      const catalog = (await loadCatalog(PREVIEW_TARGET)).effects;
      const changed = await changedOnCard(session, catalog, imports, customs, cover);
      if (run === cardUpdateRun.current) setCardUpdates(changed);
    } catch (error) {
      console.warn(error);
      if (run === cardUpdateRun.current) setCardUpdates(new Set());
    }
  }

  /** Opens the card picker, then reads the card that the user picks. */
  async function connectCard() {
    let root;
    try {
      root = await pickCard();
    } catch (error) {
      if (errorName(error) !== 'AbortError') {
        console.error(error);
        setConnectMessage({
          tone: 'error',
          lines: [errorName(error) === 'NotAllowedError' ? t.cardPermission : t.cardConnectError],
        });
      }
      return;
    }
    await openCard(root);
  }

  /** Reads the card of an earlier visit again, after the user allows editing it. */
  async function reconnectCard() {
    if (!lastCard) return;
    try {
      if (!(await allowCard(lastCard))) {
        setConnectMessage({ tone: 'error', lines: [t.cardPermission] });
        return;
      }
    } catch (error) {
      console.error(error);
      setConnectMessage({ tone: 'error', lines: [t.cardNotInserted] });
      return;
    }
    await openCard(lastCard, t.cardNotInserted);
  }

  /** Reads the card and shows what it holds as the selection. `failure` is the error text. */
  async function openCard(root: CardDirectory, failure = t.cardConnectError) {
    const run = (cardRun.current += 1);
    setCardTask({ kind: 'reading' });
    setConnectMessage(null);
    setApplyMessage(null);
    setRemoveMessage(null);
    try {
      const catalog = await loadCatalog(PREVIEW_TARGET);
      const opened = await openSession(root, [...catalog.effects, ...imported], family);
      if (run !== cardRun.current) return;
      const fit = adoptCard(opened);
      // The recipes of the camera are those of its recipe file: the page shows and edits them.
      const session = await withFamily(opened, familyOf(fit.key));
      if (run !== cardRun.current) return;
      recipeLibrary.dropCardChoice();
      if (session.recipes) recipeLibrary.adoptCard(familyOf(fit.key), session.recipes);
      setCard(session);
      setLastCard(root);
      void saveLastCard(root);
      resetBuild();
      if (fit.support) prefetchPackage(fit.support.targets, fit.id, guideLanguage(language));
      // The imports and the custom covers of an earlier browser come back with the card. The
      // card works without them.
      const adopted = await adoptImports(importLibrary, root, session, root.name, catalog).catch((error) => {
        console.warn(error);
        return null;
      });
      if (run === cardRun.current) {
        await refreshCardUpdates(session, {
          customs: adopted?.custom ?? customizations,
          cover: adopted?.cover ?? scheme,
          imports: importsForCamera(adopted?.imports ?? allImported, fit.key),
        });
      }
    } catch (error) {
      console.error(error);
      if (run === cardRun.current) setConnectMessage({ tone: 'error', lines: [failure] });
    } finally {
      if (run === cardRun.current) setCardTask({ kind: 'idle' });
    }
  }

  /** Runs one action of Remove GRKit on the connected card, then reads the card again. */
  async function removeAction(
    task: CardTask,
    action: (session: CardSession) => Promise<void>,
    done: readonly string[],
  ) {
    if (!card) return;
    const session = card;
    const run = cardRun.current;
    setApplyMessage(null);
    setRemoveMessage(null);
    setTaskArea('remove');
    setCardTask(task);
    try {
      await action(session);
      const catalog = await loadCatalog(PREVIEW_TARGET);
      const next = await openSession(session.root, [...catalog.effects, ...imported], family);
      if (run !== cardRun.current) return;
      setCard(next);
      setRemoveMessage({ tone: 'ok', lines: done });
    } catch (error) {
      console.error(error);
      if (run === cardRun.current) setRemoveMessage({ tone: 'error', lines: cardErrorLines(error, t, false) });
    } finally {
      if (run === cardRun.current) setCardTask({ kind: 'idle' });
    }
  }

  const uninstallCard = (data: boolean, scriptsOff: boolean) =>
    removeAction(
      { kind: 'finishing' },
      async (session) => {
        await removeGrkit(session.root, data);
        if (scriptsOff) await writeFiles(session.root, await scriptsOffCardFiles(camera.id));
        trackCardUninstall(camera, data, scriptsOff);
      },
      scriptsOff ? [t.uninstallDone, t.scriptsOffNext] : [t.uninstallDone],
    );

  const scriptsOffCard = () =>
    removeAction(
      { kind: 'writing', written: 0, total: 2 },
      async (session) => {
        await writeFiles(session.root, await scriptsOffCardFiles(camera.id));
        trackScriptsOff(camera);
      },
      [t.scriptsOffDone],
    );

  const cleanModeset = () =>
    removeAction(
      { kind: 'finishing' },
      (session) => removeModesetFiles(session.root, session.state),
      [t.modesetCleaned],
    );

  function chooseMode(next: InstallMode) {
    setMode(next);
    saveMode(next);
    setApplyMessage(null);
    setRemoveMessage(null);
  }

  function disconnectCard() {
    cardRun.current += 1;
    cardUpdateRun.current += 1;
    setCard(null);
    setCardUpdates(new Set());
    setLastCard(null);
    void forgetLastCard();
    setConnectMessage(null);
    setApplyMessage(null);
    setRemoveMessage(null);
  }

  /** The changes from the card to the selection: `checked` gives the checked effect IDs. */
  function cardChanges(session: CardSession, checked: readonly string[]): CardChanges {
    const changes = planChanges(
      session.state,
      __GRKIT_VERSION__,
      plan.modules,
      plan.includeEffects
        ? { before: [...session.effects.keys()], after: checked, changed: [...cardUpdates] }
        : null,
      recipeLibrary.cardChange(session),
      pictureChange(session.state.shutdownPicture, picture),
    );
    return session.written && changes.grkit === 'update' ? { ...changes, grkit: 'same' } : changes;
  }

  /** Writes the changes that the user confirmed, then reads the card again. */
  async function applyCard() {
    if (!card || !targets) return;
    const run = cardRun.current;
    setApplyMessage(null);
    setRemoveMessage(null);
    setTaskArea('apply');
    setCardTask({ kind: 'preparing', received: 0 });
    // Until the write starts, the card is as it was.
    let writing = false;
    try {
      const paths = retryRun.current?.run === run ? retryRun.current.paths : new Set<string>();
      const { install, effectCount } = await prepareCardWrite(
        packageInput(targets), card, paths, recipeLibrary, picture,
        {
          differences(changed) {
            if (run === cardRun.current) setCardUpdates(changed);
          },
          progress(received) {
            if (run === cardRun.current) setCardTask({ kind: 'preparing', received });
          },
          rescan() {
            writing = true;
          },
        },
      );
      if (run !== cardRun.current) return;
      const planned = install.changes;
      writing = true;
      retryRun.current = { run, paths };
      const written = await executeInstall(install, ({ written, total }) => {
        if (run !== cardRun.current) return;
        setCardTask(written < total ? { kind: 'writing', written, total } : { kind: 'finishing' });
      }, paths);
      if (run !== cardRun.current) return;
      retryRun.current = null;
      setCard(written);
      // The card has the picture now, or no picture.
      setPicture(null);
      await refreshCardUpdates(written);
      setApplyMessage({
        tone: 'ok',
        // The camera steps after the write: the MENU step for a first install and for SD scripts
        // that were off, then GRK in ADJ.
        lines: [
          t.cardDone,
          t.cardStepInsert,
          ...(planned.grkit === 'install' ? [t.cardDoneFirst] : planned.scriptsOn ? [t.cardEnable] : []),
          t.steps[3]!.join(''),
        ],
      });
      trackCardWrite(
        camera,
        plan,
        effectCount,
        language,
        planned.grkit === 'same' ? 'change' : planned.grkit,
      );
    } catch (error) {
      console.error(error);
      if (run === cardRun.current) {
        // Before the write, an error of the File System Access API is the card's, and another
        // error is the package's. During the write, each error is the card's.
        const problem = !writing && !(error instanceof DOMException) ? packageProblem(error) : null;
        if (problem) trackDownloadError(camera, 'card', appBrowser, error);
        setApplyMessage({
          tone: 'error',
          lines: problem ? [packageErrorText(problem, t, true)] : cardErrorLines(error, t, writing),
        });
      }
    } finally {
      if (run === cardRun.current) setCardTask({ kind: 'idle' });
    }
  }

  function clearApplyMessage() {
    setApplyMessage(null);
  }

  return {
    card, lastCard, cardTask, taskArea, connectMessage, applyMessage, removeMessage,
    mode, chooseMode, connectCard, reconnectCard, disconnectCard,
    uninstallCard, scriptsOffCard, cleanModeset, cardChanges, applyCard,
    picture, setPicture, cardUpdates, refreshCardUpdates, readCardRecipes, clearApplyMessage,
  };
}
