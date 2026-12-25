import type { ReactNode } from "react";

export function Page(props: { title: string; description: string; children: ReactNode }) {
  return (
    <div className="mx-auto w-full max-w-5xl space-y-6 p-8">
      <header className="space-y-1">
        <h1 className="text-3xl font-semibold">{props.title}</h1>
        <p className="text-muted-foreground text-sm">{props.description}</p>
      </header>
      {props.children}
    </div>
  );
}

export function Card(props: { title: string; children: ReactNode }) {
  return (
    <section className="bg-card space-y-4 rounded-2xl border p-5">
      <h2 className="text-xl font-medium">{props.title}</h2>
      {props.children}
    </section>
  );
}
