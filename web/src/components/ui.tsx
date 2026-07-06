// A tiny shared UI kit so every tab looks consistent. Pure presentational components.

import type { ReactNode } from "react";

export function Card({
  title,
  subtitle,
  right,
  children,
  span,
}: {
  title?: string;
  subtitle?: string;
  right?: ReactNode;
  children: ReactNode;
  span?: boolean;
}) {
  return (
    <section className={`card${span ? " card-span" : ""}`}>
      {(title || right) && (
        <header className="card-head">
          <div>
            {title && <h3>{title}</h3>}
            {subtitle && <p className="card-sub">{subtitle}</p>}
          </div>
          {right}
        </header>
      )}
      <div className="card-body">{children}</div>
    </section>
  );
}

export function Stat({
  label,
  value,
  hint,
}: {
  label: string;
  value: ReactNode;
  hint?: string;
}) {
  return (
    <div className="stat" title={hint}>
      <div className="stat-value">{value}</div>
      <div className="stat-label">{label}</div>
    </div>
  );
}

export function StatGrid({ children }: { children: ReactNode }) {
  return <div className="stat-grid">{children}</div>;
}

/** A labelled progress/level bar. value and max define fill; tone picks the accent. */
export function Bar({
  label,
  value,
  max = 1,
  tone = "accent",
  caption,
}: {
  label?: string;
  value: number;
  max?: number;
  tone?: "accent" | "warn" | "danger" | "good" | "muted";
  caption?: string;
}) {
  const pct = max <= 0 ? 0 : Math.max(0, Math.min(1, value / max)) * 100;
  return (
    <div className="bar-row">
      {label && <span className="bar-label">{label}</span>}
      <span className="bar-track">
        <span className={`bar-fill bar-${tone}`} style={{ width: `${pct}%` }} />
      </span>
      {caption && <span className="bar-caption">{caption}</span>}
    </div>
  );
}

export function Badge({
  children,
  tone = "muted",
  title,
}: {
  children: ReactNode;
  tone?: "muted" | "accent" | "warn" | "danger" | "good";
  title?: string;
}) {
  return (
    <span className={`badge badge-${tone}`} title={title}>
      {children}
    </span>
  );
}

export function Empty({ children }: { children: ReactNode }) {
  return <div className="empty">{children}</div>;
}
