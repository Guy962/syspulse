import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { App } from "./App";

describe("App", () => {
  it("states that no diagnostic data has been collected", () => {
    const markup = renderToStaticMarkup(<App />);

    expect(markup).toContain("Aucune donnée n’a encore été collectée.");
  });
});
