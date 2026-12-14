export interface ClaudeStatus {
  installed: boolean;
  /** Set after Claude Code answered with a sign-in error. */
  problem: "signin" | null;
}

export interface Help {
  title: string;
  steps: string[];
}

/** What to show when Claude Code is not ready. Null when it is. */
export function claudeHelp(s: ClaudeStatus): Help | null {
  if (!s.installed) {
    return {
      title: "Claude Code is not installed",
      steps: [
        "Install Node.js from nodejs.org if you do not have it.",
        "Open a terminal and run: npm install -g @anthropic-ai/claude-code",
        "Run claude in a terminal and sign in.",
        "Come back here and send a message.",
      ],
    };
  }
  if (s.problem === "signin") {
    return {
      title: "Claude Code needs you to sign in",
      steps: ["Run claude in a terminal and sign in with your Claude account.", "Come back here and send a message again."],
    };
  }
  return null;
}

/** What to show when Google's Gemini CLI is not ready. Null when it is. */
export function geminiCliHelp(s: ClaudeStatus): Help | null {
  if (!s.installed) {
    return {
      title: "Gemini CLI is not installed",
      steps: [
        "Install Node.js from nodejs.org if you do not have it.",
        "Open a terminal and run: npm install -g @google/gemini-cli",
        "Run gemini in a terminal and choose Login with Google.",
        "Come back here and send a message.",
      ],
    };
  }
  if (s.problem === "signin") {
    return {
      title: "Gemini CLI needs you to sign in",
      steps: ["Run gemini in a terminal and choose Login with Google.", "Come back here and send a message again."],
    };
  }
  return null;
}
