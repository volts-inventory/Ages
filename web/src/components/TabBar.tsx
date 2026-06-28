// The seven-tab navigation bar.

export interface TabDef {
  id: string;
  label: string;
}

export function TabBar({
  tabs,
  active,
  onSelect,
}: {
  tabs: TabDef[];
  active: string;
  onSelect: (id: string) => void;
}) {
  return (
    <nav className="tabbar">
      {tabs.map((t, i) => (
        <button
          key={t.id}
          className={`tab${t.id === active ? " tab-on" : ""}`}
          onClick={() => onSelect(t.id)}
        >
          <span className="tab-num">{i + 1}</span>
          {t.label}
        </button>
      ))}
    </nav>
  );
}
