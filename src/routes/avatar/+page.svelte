<script lang="ts">
    import { onMount } from "svelte";
    import { invoke } from "@tauri-apps/api/core";
    import { listen } from "@tauri-apps/api/event";
    import {
        parseMessage,
        createDemoMessage,
        isCurrentlyThinking,
        type MessagePart,
    } from "$lib/utils/messageParser";
    import SendMessage from "$lib/components/avatar/SendMessage.svelte";
    import ChatCloud from "$lib/components/avatar/ChatCloud.svelte";
    import { Settings, SquarePlus } from "lucide-svelte";
    import { Button } from "$lib/components/ui/button";
    import { globalConfig } from "$lib/stores/globalConfig.svelte";
    import DefaultAvatar from "$lib/components/avatar/DefaultAvatar.svelte";
    import { fade } from "svelte/transition";
    import { getScreenshotsContext } from "$lib/utils/commands";

    // --- State ---
    let chatCloud = $state<HTMLDivElement | null>(null);
    let avatarContainer = $state<HTMLDivElement | null>(null);
    let customPrompt = $state("");
    let error = $state("");
    let fullMessageContent = $state(""); // Holds the raw, concatenated string
    let messageParts = $state<MessagePart[]>([]); // Holds the parsed components

    let isMessageVisible = $state(false);
    let isFocused = $state(false);
    let isStreaming = $state(false);
    let isCallingModel = $state(false);
    let isThinking = $state(false);
    let isProcessing = $derived(isCallingModel || isStreaming || isThinking);
    let chatSessionId = $state<number | null>(null);
    let currentTool = $state<string>("");
    let currentNotification = $state<{ id: string; fromTest: boolean } | null>(
        null,
    );
    let withScreenshotsContext = $state(false);

    // --- Constants ---
    const AVATAR_HEIGHT = 80;
    const AVATAR_WIDTH = 40;
    const WINDOW_PADDING = 40;
    const GAP = 8;
    const DEFAULT_WINDOW_SIZE = {
        width: AVATAR_WIDTH + WINDOW_PADDING * 2,
        height: AVATAR_HEIGHT + WINDOW_PADDING,
    };

    const updateWindowSize = () => {
        let newWidth: number, newHeight: number;

        if (isMessageVisible && chatCloud) {
            const cloudElement = chatCloud.firstElementChild;
            if (cloudElement) {
                const maxHeight = 560;

                const actualHeight = Math.min(
                    cloudElement.scrollHeight || cloudElement.clientHeight,
                    maxHeight,
                );

                newWidth = 400 + WINDOW_PADDING * 2;
                newHeight =
                    actualHeight + AVATAR_HEIGHT + GAP + WINDOW_PADDING * 2;
            } else {
                // Fallback if the element isn't there
                newWidth = DEFAULT_WINDOW_SIZE.width;
                newHeight = DEFAULT_WINDOW_SIZE.height;
            }
        } else {
            newWidth = DEFAULT_WINDOW_SIZE.width;
            newHeight = DEFAULT_WINDOW_SIZE.height;
        }

        invoke("resize_avatar_window", {
            width: newWidth,
            height: newHeight,
        });
    };

    $effect(() => {
        isMessageVisible;
        // Add a small delay to ensure content is rendered before measuring
        setTimeout(() => {
            updateWindowSize();
        }, 50);
    });

    $effect(() => {
        // When the raw message content changes, re-parse it
        messageParts = parseMessage(fullMessageContent);
        if (isStreaming) {
            isThinking = isCurrentlyThinking(fullMessageContent);
        }

        // Keep isCallingModel true until we have content
        if (isCallingModel && fullMessageContent.length > 0) {
            isCallingModel = false;
            customPrompt = "";
        }

        if (error) {
            isCallingModel = false;
            isStreaming = false;
            isThinking = false;
            withScreenshotsContext = false;
        }
    });

    $effect(() => {
        // When parts update, trigger a window resize
        if (messageParts.length > 0) {
            setTimeout(() => {
                updateWindowSize();
            }, 50);
        }
    });

    const showMessage = (message: string) => {
        fullMessageContent = message;
        isMessageVisible = true;
        setTimeout(() => {
            updateWindowSize();
        }, 100);
    };

    const hideMessage = () => {
        if (!isMessageVisible) return;
        isMessageVisible = false;
    };

    const toggleMessage = () => {
        if (isMessageVisible) {
            hideMessage();
        } else if (fullMessageContent || error) {
            isMessageVisible = true; // Just show, no need to pass content
        }
    };

    const handleKeydown = (e: KeyboardEvent) => {
        if (e.key === "Escape") hideMessage();
    };

    async function callModel(stream: boolean) {
        const prompt = customPrompt.trim();

        if (!prompt) {
            error = "Prompt cannot be empty";
            return;
        }

        isCallingModel = true;
        error = "";

        if (chatSessionId) {
            // Append user message to existing history
            fullMessageContent += `\n\n---\n\n**User**: ${prompt}\n\n---\n\n**Assistant**: `;
        } else {
            fullMessageContent = "";
        }

        setTimeout(() => {
            updateWindowSize();
        }, 100);

        let extraContext = "";

        if (withScreenshotsContext) {
            const context = await getScreenshotsContext();
            extraContext = `${context}\n\n`;
        }

        try {
            chatSessionId = await invoke<number>("call_model", {
                prompt: `${extraContext}${prompt}`,
                stream,
                sessionId: chatSessionId,
            });
        } catch (err) {
            error = `Call failed: ${err}`;
            isCallingModel = false;
        } finally {
            withScreenshotsContext = false;
        }
    }

    async function stopModel() {
        try {
            await invoke("stop_model");
        } catch (err) {
            console.error("Failed to stop model:", err);
            error = `Failed to stop model: ${err}`;
        }
    }

    async function openConfigWindow() {
        try {
            await invoke("create_main_window");
        } catch (err) {
            console.error("Failed to open config window:", err);
            error = `Failed to open config: ${err}`;
        }
    }

    async function newChat() {
        chatSessionId = null;
        showMessage("*Waiting for user input*...");
    }

    const handleNotification = async (action: string) => {
        try {
            if (!currentNotification) return;

            const { id, fromTest } = currentNotification;
            currentNotification = null;

            await invoke("handle_notification_response", {
                response: {
                    id,
                    action,
                    timestamp: Date.now(),
                    from_test: fromTest,
                },
            });
        } catch (err) {
            console.error("Failed to handle notification accept:", err);
        }
    };

    onMount(async () => {
        const unlistenChunk = await listen<string>("call-chunk", (event) => {
            if (!isMessageVisible) {
                isMessageVisible = true;
            }
            isStreaming = true;
            // Append to the raw string. The $effect will handle parsing and thinking state.
            fullMessageContent += event.payload;
            console.log(fullMessageContent);
        });

        const unlistenToolCall = await listen<string>("tool-call", (event) => {
            currentTool = event.payload;
        });

        const unlistenComplete = await listen("call-complete", () => {
            isStreaming = false;
            isThinking = false;
        });

        const unlistenErrors = await listen<string>("error", (event) => {
            error = event.payload;
            isStreaming = false;
            isCallingModel = false;
            isThinking = false;
            setTimeout(() => {
                updateWindowSize();
            }, 50);
        });

        const unlistenSuggestion = await listen<number>(
            "suggestion",
            async (event) => {
                chatSessionId = event.payload;
                if (chatSessionId === -1) {
                    isCallingModel = true;
                    fullMessageContent = "";
                    setTimeout(() => {
                        updateWindowSize();
                    }, 100);
                } else {
                    // Load history
                    try {
                        const history = await invoke<
                            { role: string; content: string }[]
                        >("get_chat_history", {
                            sessionId: chatSessionId,
                        });

                        const validMessages = history.filter(
                            (msg) => msg.role !== "system",
                        );
                        if (validMessages.length > 0) {
                            const lastMessage =
                                validMessages[validMessages.length - 1];
                            fullMessageContent = lastMessage.content;
                        } else {
                            fullMessageContent = "";
                        }

                        isMessageVisible = true;
                        setTimeout(() => {
                            updateWindowSize();
                        }, 100);
                    } catch (err) {
                        error = `Failed to load history: ${err}`;
                    }
                }
            },
        );

        const unlistenCancelled = await listen("call-cancelled", () => {
            error = "";
            isCallingModel = false;
            isStreaming = false;
            isThinking = false;
            if (fullMessageContent) {
                // Close any open thinking blocks before adding the stopped message
                let updatedContent = fullMessageContent;
                if (isCurrentlyThinking(fullMessageContent)) {
                    updatedContent += "</think>";
                }
                fullMessageContent =
                    updatedContent + "\n\n*... Model stopped by user*";
            } else {
                fullMessageContent = "*Model stopped by user*";
                isMessageVisible = true;
            }
        });

        const unlistenSetConfigValue = await listen(
            "set-config-value",
            async () => {
                await globalConfig.loadConfig();
            },
        );

        const unlistenNotification = await listen<{
            id: string;
            from_test: boolean;
        }>("notification", (event) => {
            currentNotification = {
                id: event.payload.id,
                fromTest: event.payload.from_test,
            };
        });

        const demoMessage = createDemoMessage();
        showMessage(demoMessage);

        if (globalConfig.enable_background_tasks) {
            await invoke("init_background_task_manager");
        }
    });
</script>

<svelte:window
    onkeydown={handleKeydown}
    onfocus={() => (isFocused = true)}
    onblur={() => (isFocused = false)}
/>

<svelte:head>
    <link
        rel="stylesheet"
        href="https://cdnjs.cloudflare.com/ajax/libs/highlight.js/11.11.1/styles/github.min.css"
    />
</svelte:head>

<div
    class="w-screen h-screen bg-transparent overflow-hidden cursor-grab select-none relative font-sans active:cursor-grabbing p-5"
    data-tauri-drag-region
>
    <div
        bind:this={avatarContainer}
        class="absolute -bottom-4 -right-2 scale-[75%] overflow-hidden transition-all duration-300 ease-out z-2"
        onclick={() => (isMessageVisible = !isMessageVisible)}
        role="button"
        tabindex="0"
        onkeydown={(e) => e.key === "Enter" && toggleMessage()}
        data-tauri-drag-region
    >
        <DefaultAvatar
            {isStreaming}
            {isCallingModel}
            {isFocused}
            {isThinking}
            notification={currentNotification}
            {handleNotification}
        />
    </div>
    <!-- {#if currentNotification}
        <div
            class="absolute bottom-7.5 right-7.5 w-[60px] h-[60px] rounded-full bg-yellow-400 animate-ping z-1 [animation-duration:_1.5s]"
        ></div>
    {/if} -->

    {#if isFocused}
        <div
            transition:fade
            class={`absolute bottom-2 ${isMessageVisible ? "right-[110px]" : "right-[80px]"} z-30 transition delay-150 duration-300 ease-in-out `}
        >
            {#if isMessageVisible}
                <Button
                    class="h-8 w-26 px-2"
                    size="none"
                    variant="secondary"
                    onclick={newChat}
                    title="New Chat"
                    disabled={isStreaming}
                >
                    <SquarePlus class="w-5 h-5" />
                    New Chat
                </Button>
            {/if}
            <Button
                class=""
                variant="secondary"
                size="icon"
                onclick={openConfigWindow}
                title="Open Configuration"
            >
                <Settings class="w-8 h-8" />
            </Button>
        </div>
    {/if}

    {#if isMessageVisible && isFocused}
        <SendMessage
            bind:customPrompt
            bind:withScreenshotsContext
            {isProcessing}
            onSend={() => callModel(true)}
            onStop={stopModel}
        />
    {/if}

    <div bind:this={chatCloud}>
        <ChatCloud
            parts={messageParts}
            {error}
            {isProcessing}
            visible={isMessageVisible}
            onContentChanged={updateWindowSize}
            {chatSessionId}
            {currentTool}
            {isThinking}
        />
    </div>
</div>
