import { Activity } from "lucide-react";

export function App() {
  return (
    <main className="flex min-h-screen items-center justify-center bg-slate-950 px-6 text-slate-100">
      <section
        aria-labelledby="app-title"
        className="w-full max-w-2xl rounded-2xl border border-slate-800 bg-slate-900 p-8 shadow-xl"
      >
        <div className="mb-8 flex items-center gap-3 text-cyan-300">
          <Activity aria-hidden="true" size={24} />
          <span className="text-sm font-semibold tracking-[0.2em] uppercase">
            SysPulse
          </span>
        </div>
        <h1 id="app-title" className="text-3xl font-semibold tracking-tight">
          Diagnostic de votre ordinateur
        </h1>
        <p className="mt-4 leading-7 text-slate-300">
          Aucune donnée n’a encore été collectée.
        </p>
        <p className="mt-2 text-sm leading-6 text-slate-400">
          Les relevés apparaîtront ici lorsqu’ils seront disponibles.
        </p>
      </section>
    </main>
  );
}
