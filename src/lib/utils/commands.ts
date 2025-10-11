import type { Screenshot, UserIntentionHistory } from "$lib/types";
import { invoke } from "@tauri-apps/api/core";

export async function takeScreenshot(
  type: "fullscreen" | "window",
): Promise<{ screenshot: Screenshot | null; error: string }> {
  try {
    const error = "";

    const screenshot = await invoke<Screenshot>("take_screenshot", {
      screenType: type,
      fromTest: true,
    });
    const imagePath = `Screenshot (${type})`;

    return { screenshot, error };
  } catch (err) {
    return {
      screenshot: null,
      error: err instanceof Error ? err.message : String(err),
    };
  }
}

export async function getScreenshotsContext(
  timeWindowMinutes?: number,
): Promise<string> {
  try {
    const result = await invoke<string>("screenshots_context", {
      timeWindowMinutes: timeWindowMinutes || null,
    });

    return result;
  } catch (error) {
    console.error("Failed to analyze user intention:", error);
    throw new Error(error as string);
  }
}

export async function getScreenshotOCR(): Promise<string> {
  try {
    const { lines } = await invoke<{ lines: string[] }>(
      "extract_text_from_screenshot",
    );

    return lines.join("\n");
  } catch (error) {
    console.error("Failed to analyze user intention:", error);
    throw new Error(error as string);
  }
}

export async function analyzeUserIntention(
  timeWindowMinutes?: number,
): Promise<UserIntentionHistory> {
  try {
    const result = await invoke<UserIntentionHistory>(
      "analyze_user_intention_command",
      {
        timeWindowMinutes: timeWindowMinutes || 15,
        fromTest: false,
      },
    );

    return result;
  } catch (error) {
    console.error("Failed to analyze user intention:", error);
    throw new Error(error as string);
  }
}

export async function getUserIntentions(
  limit?: number,
): Promise<UserIntentionHistory[]> {
  try {
    const result = await invoke<UserIntentionHistory[]>(
      "get_user_intentions_command",
      {
        limit: limit || 10,
      },
    );

    return result;
  } catch (error) {
    console.error("Failed to get user intentions:", error);
    throw new Error(error as string);
  }
}

export async function startIntentionAnalysis(
  intervalMinutes?: number,
): Promise<string> {
  try {
    const result = await invoke<string>("start_intention_analysis_command", {
      intervalMinutes: intervalMinutes || 15,
    });

    return result;
  } catch (error) {
    console.error("Failed to start intention analysis:", error);
    throw new Error(error as string);
  }
}
