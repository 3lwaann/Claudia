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
        "Run gemini in a terminal and sign in with a work or school account, or a Gemini API key.",
        "For a personal Google account, use Antigravity instead.",
      ],
    };
  }
  if (s.problem === "signin") {
    return {
      title: "Gemini CLI needs you to sign in",
      steps: [
        "Google no longer allows personal Google accounts in Gemini CLI.",
        "Use a work or school account or an API key, or use Antigravity (Gemini with your Google login).",
        "Run gemini in a terminal, sign in, then send a message again.",
      ],
    };
  }
  return null;
}

/** What to show when Google's Antigravity CLI (agy) is not ready. Null when it is. */
export function antigravityHelp(s: ClaudeStatus): Help | null {
  if (!s.installed) {
    return {
      title: "Antigravity CLI is not installed",
      steps: [
        "Install it from antigravity.google/docs/cli and follow the steps there.",
        "Run agy in a terminal and sign in with your Google account.",
        "Come back here and send a message.",
      ],
    };
  }
  if (s.problem === "signin") {
    return {
      title: "Antigravity CLI needs you to sign in",
      steps: ["Run agy in a terminal and sign in with your Google account.", "Come back here and send a message again."],
    };
  }
  return null;
}
