#!/usr/bin/env node
// Plays both CLIs. A "logged-out" file next to the link that started it ends the login.
import { spawn } from "node:child_process";
import { appendFileSync, existsSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { createInterface } from "node:readline";

const marker = join(dirname(process.argv[1]), "logged-out");
const isLoggedOut = existsSync(marker);
const command = process.argv.slice(2).join(" ");
const input = createInterface({ input: process.stdin });

const bucket = (window, remaining_fraction, rest) => ({ window, remaining_fraction, ...rest });
const meter = (meterId, usedPercent) => ({
  meterId,
  usedPercent,
  resetsAt: "2026-12-14T18:20:00.000Z",
});

if (command === "usage --json") {
  if (isLoggedOut) {
    console.error("Error: Please sign in to view account usage.");
    process.exit(1);
  }
  const reset_time = "2026-12-20T13:55:25Z";
  const groups = [
    { name: "Gemini Models", buckets: [bucket("weekly", 0.25, { reset_time }), bucket("5h", 1)] },
    {
      name: "Claude and GPT models",
      buckets: [bucket("weekly", 0, { reset_time }), bucket("5h", 1, { disabled: true })],
    },
  ];
  console.log(JSON.stringify({ command: { data: { groups } } }));
  process.exit();
}

if (command === "models") {
  console.log("Fetching available models...");
  console.log(
    "gemini-neon-high\tGemini Neon (High)\ngemini-neon-low\tGemini Neon (Low)\n" +
      "gemini-maestro\tGemini Maestro (Argon)\nclaude-opus-high\tClaude Opus (High)",
  );
  process.exit();
}

if (command) {
  // Like Claude's adapter, the login involves a second process.
  const helper = spawn("sleep", ["60"]);
  writeFileSync(join(dirname(process.argv[1]), "helper-pid"), String(helper.pid));
  console.log(`Open this link:\n\n  https://example.com/login?for=${encodeURIComponent(command)}\n`);
  input.on("line", (code) => {
    if (code === "incomplete") return console.error("That doesn't look like the full code.");
    if (code !== "good-code") {
      console.error("That code wasn't accepted.");
      process.exit(1);
    }
    rmSync(marker);
    helper.kill();
    process.exit();
  });
} else {
  appendFileSync(join(dirname(process.argv[1]), "pids"), `${process.pid}\n`);
  const select = (id, category, values) => ({
    id,
    name: id,
    category,
    type: "select",
    currentValue: "default",
    options: values.map((value) => ({ value, name: value.toUpperCase() })),
  });
  const configOptions = (model) => [
    select("model", "model", ["default", "opus", "haiku"]),
    ...(model === "haiku" ? [] : [select("effort", "thought_level", ["default", "low", "max"])]),
  ];
  let hasChat = false;
  let fiveHoursUsed = 12;
  const results = {
    initialize: () => ({ protocolVersion: 1, agentCapabilities: {} }),
    "auth/status": () => ({ state: isLoggedOut ? "unauthenticated" : "authenticated" }),
    "session/new": () => {
      hasChat = true;
      return { sessionId: "chat", configOptions: configOptions("default") };
    },
    "session/set_config_option": ({ value }) => ({ configOptions: configOptions(value) }),
    "quota/status": () => {
      const pools = currentPools();
      fiveHoursUsed = 42.2;
      return { pools };
    },
  };
  const currentPools = () =>
      hasChat
        ? [
            { poolId: "plan", label: "Plan usage", meters: [meter("five_hour", fiveHoursUsed), meter("seven_day", 0)] },
            { poolId: "seven_day_opus", label: "Opus weekly", meters: [meter("seven_day", 7)] },
            { poolId: "seven_day_sonnet", label: "Sonnet weekly", meters: [meter("seven_day", 0)] },
            { poolId: "extra_usage", label: "Extra usage", meters: [meter("monthly_cap", 3)] },
          ]
        : [];
  input.on("line", (line) => {
    const { id, method, params } = JSON.parse(line);
    console.log(JSON.stringify({ jsonrpc: "2.0", id, result: results[method](params) }));
  });
}
