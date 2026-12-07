import type { ReactNode } from "react";

/* The Groups drawer over the cosmos stage: closed by default (the stage keeps its full width), opened with the small
   toggle, closed with ✕ or Esc (GraphPage's key handler, see cosmos.escapeTarget). A slim translucent panel on the right;
   a bottom sheet on phones (Graph.css). While closed it is inert, so it never takes keyboard focus. */
export function GroupsDrawer({open, onOpen, onClose, toggle, title, children, button = true}: {
  open: boolean; onOpen: () => void; onClose: () => void; toggle: ReactNode; title: ReactNode; children: ReactNode;
  /** false when the page has its own toggle (the map card's scope pill) */
  button?: boolean;
}) {
  return (
    <>
      {button && <button type="button" className="kg-ov kg-groups-btn" aria-expanded={open} aria-controls="kg-groups" hidden={open} onClick={onOpen}>
        {toggle}<span aria-hidden="true">▸</span>
      </button>}
      <aside id="kg-groups" className={`kg-ov kg-groups ${open ? "open" : ""}`} aria-label="Groups and settings" aria-hidden={!open} inert={!open ? true : undefined}>
        <header className="kg-groups-head">
          {title}
          <button type="button" className="kg-x" aria-label="Close the groups panel" onClick={onClose}>✕</button>
        </header>
        <div className="kg-groups-body">{children}</div>
      </aside>
    </>
  );
}
