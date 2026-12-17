// The signed-in app: top bar, left rail and the center pane chosen by the hash route.
import { useEffect } from 'react';
import { Navigate, Route, Routes } from 'react-router';
import { useBoards } from '../../api/queries';
import type { CurrentUser } from '../../api/types';
import { paths, patterns, useCurrentView } from '../../lib/routes';
import { BoardSettingsRoute } from '../admin/BoardSettingsView';
import { BoardRoute } from '../board/BoardView';
import { CallRoute } from '../call/CallView';
import { ChannelRoute } from '../channel/ChannelView';
import { startPresence } from '../presence/controller';
import { TaskRoute } from '../task/TaskView';
import { TranscriptDialogHost } from '../channel/TranscriptDialog';
import { Nav } from './Nav';
import { Topbar } from './Topbar';

export function Shell({ me }: { me: CurrentUser }) {
  const view = useCurrentView();
  useEffect(() => startPresence(), [me.id]);

  return (
    <div className="app">
      <header id="topbar" className="topbar"><Topbar me={me} /></header>
      <div className="workbench">
        <aside id="nav" className="nav" aria-label="Workspace navigation"><Nav me={me} /></aside>
        <main id="main" className={`main${view.kind === 'channel' ? ' main-chat' : ''}`}>
          <Routes>
            <Route path={patterns.board} element={<BoardRoute />} />
            <Route path={patterns.sprint} element={<BoardRoute />} />
            <Route path={patterns.call} element={<CallRoute />} />
            <Route path={patterns.channel} element={<ChannelRoute />} />
            <Route path={patterns.task} element={<TaskRoute />} />
            <Route path={patterns.boardSettings} element={<BoardSettingsRoute me={me} />} />
            <Route path="*" element={<FirstBoard />} />
          </Routes>
        </main>
      </div>
      <TranscriptDialogHost />
    </div>
  );
}

/** Any other address opens the first board, or the empty board view when there is none. */
function FirstBoard() {
  const boards = useBoards();
  if (!boards.data) return null;
  const first = boards.data[0];
  return first ? <Navigate to={paths.board(first.slug)} replace /> : <BoardRoute />;
}
