<script lang="ts">
    import { onMount } from "svelte";
    import { invoke } from "@tauri-apps/api/core";
    import { Button } from "$lib/components/ui/button";
    import {
        Trash2,
        MessageSquare,
        Calendar,
        ChevronDown,
        ChevronUp,
    } from "lucide-svelte";
    import { fade, slide } from "svelte/transition";

    import AlertModal from "$lib/components/AlertModal.svelte";

    type ChatSession = {
        id: number;
        title: string;
        created_at: string;
        updated_at: string;
    };

    type Message = {
        role: string;
        content: string;
    };

    let sessions = $state<ChatSession[]>([]);
    let isLoading = $state(false);
    let error = $state("");
    let expandedSessionId = $state<number | null>(null);
    let sessionMessages = $state<Record<number, Message[]>>({});
    let loadingMessages = $state<Record<number, boolean>>({});

    // Pagination state
    let limit = 20;
    let offset = $state(0);
    let hasMore = $state(true);

    // Selection state
    let selectedSessions = $state<Set<number>>(new Set());

    // Alert Modal state
    let showAlert = $state(false);
    let alertTitle = $state("");
    let alertDescription = $state("");
    let alertOnConfirm = $state<() => void>(() => {});

    async function loadSessions(reset = false) {
        if (isLoading) return;
        isLoading = true;
        error = "";

        if (reset) {
            sessions = [];
            offset = 0;
            hasMore = true;
            selectedSessions = new Set();
        }

        try {
            const newSessions = await invoke<ChatSession[]>(
                "get_chat_sessions",
                {
                    limit,
                    offset,
                },
            );

            if (newSessions.length < limit) {
                hasMore = false;
            }

            sessions = [...sessions, ...newSessions];
            offset += limit;
        } catch (err) {
            error = `Failed to load sessions: ${err}`;
        } finally {
            isLoading = false;
        }
    }

    function toggleSelection(id: number, checked: boolean) {
        const newSet = new Set(selectedSessions);
        if (checked) {
            newSet.add(id);
        } else {
            newSet.delete(id);
        }
        selectedSessions = newSet;
    }

    function toggleSelectAll(checked: boolean) {
        if (checked) {
            selectedSessions = new Set(sessions.map((s) => s.id));
        } else {
            selectedSessions = new Set();
        }
    }

    async function deleteSession(id: number) {
        alertTitle = "Delete Chat Session";
        alertDescription =
            "Are you sure you want to delete this chat session? This action cannot be undone.";
        alertOnConfirm = async () => {
            showAlert = false;
            try {
                await invoke("delete_chat_session", { sessionId: id });
                sessions = sessions.filter((s) => s.id !== id);
                selectedSessions.delete(id);
                selectedSessions = new Set(selectedSessions);
                if (expandedSessionId === id) expandedSessionId = null;
            } catch (err) {
                error = `Failed to delete session: ${err}`;
            }
        };
        showAlert = true;
    }

    async function deleteSelectedSessions() {
        if (selectedSessions.size === 0) return;

        alertTitle = "Delete Selected Sessions";
        alertDescription = `Are you sure you want to delete ${selectedSessions.size} selected session(s)? This action cannot be undone.`;
        alertOnConfirm = async () => {
            showAlert = false;
            try {
                const sessionIds = Array.from(selectedSessions);
                await invoke("delete_chat_sessions", { sessionIds });
                sessions = sessions.filter((s) => !selectedSessions.has(s.id));
                selectedSessions = new Set();
                expandedSessionId = null;
            } catch (err) {
                error = `Failed to delete sessions: ${err}`;
            }
        };
        showAlert = true;
    }

    async function deleteAllSessions() {
        alertTitle = "Delete All Sessions";
        alertDescription =
            "Are you sure you want to delete ALL chat sessions? This action cannot be undone.";
        alertOnConfirm = async () => {
            showAlert = false;
            try {
                await invoke("delete_all_chat_sessions");
                sessions = []; // clear all
                selectedSessions = new Set();
                expandedSessionId = null;
                // Reset pagination
                offset = 0;
                hasMore = false;
            } catch (err) {
                error = `Failed to delete all sessions: ${err}`;
            }
        };
        showAlert = true;
    }

    async function openSession(id: number) {
        try {
            // await invoke("create_avatar_window");
            await invoke("emit_to_avatar", {
                event: "suggestion",
                payload: id,
            });
        } catch (err) {
            error = `Failed to open session: ${err}`;
        }
    }

    async function toggleExpand(id: number) {
        if (expandedSessionId === id) {
            expandedSessionId = null;
            return;
        }

        expandedSessionId = id;
        if (!sessionMessages[id]) {
            loadingMessages[id] = true;
            try {
                const messages = await invoke<Message[]>("get_chat_history", {
                    sessionId: id,
                });
                sessionMessages[id] = messages.filter(
                    (m) => m.role !== "system",
                );
            } catch (err) {
                console.error(
                    `Failed to load messages for session ${id}:`,
                    err,
                );
            } finally {
                loadingMessages[id] = false;
            }
        }
    }

    function formatDate(dateStr: string) {
        return new Date(dateStr).toLocaleString();
    }

    onMount(() => {
        loadSessions(true);
    });
</script>

<AlertModal
    bind:open={showAlert}
    title={alertTitle}
    description={alertDescription}
    buttonLabel="Delete"
    onConfirm={alertOnConfirm}
    onOpenChange={(open) => (showAlert = open)}
/>

<div class="space-y-6">
    <div class="flex items-center justify-between">
        <div>
            <h2 class="text-3xl font-bold tracking-tight mb-2">Chat History</h2>
            <p class="text-muted-foreground">
                View and manage your past conversations.
            </p>
        </div>
        {#if sessions.length > 0}
            <div class="flex gap-2">
                {#if selectedSessions.size > 0}
                    <Button
                        variant="destructive"
                        size="sm"
                        onclick={deleteSelectedSessions}
                    >
                        Delete Selected ({selectedSessions.size})
                    </Button>
                {/if}
                <Button
                    variant="outline"
                    size="sm"
                    class="text-destructive hover:text-destructive hover:bg-destructive/10 border-destructive/20"
                    onclick={deleteAllSessions}
                >
                    Delete All
                </Button>
            </div>
        {/if}
    </div>

    {#if error}
        <div class="p-4 bg-red-100 text-red-700 rounded-md">
            {error}
        </div>
    {/if}

    {#if sessions.length > 0}
        <div class="flex items-center gap-2 px-4">
            <input
                type="checkbox"
                class="h-4 w-4 rounded border-gray-300 text-primary focus:ring-primary cursor-pointer accent-primary"
                checked={sessions.length > 0 &&
                    selectedSessions.size === sessions.length}
                indeterminate={selectedSessions.size > 0 &&
                    selectedSessions.size < sessions.length}
                onchange={(e) => toggleSelectAll(e.currentTarget.checked)}
            />
            <span class="text-sm text-muted-foreground">Select All</span>
        </div>
    {/if}

    {#if sessions.length === 0 && !isLoading}
        <div class="text-center p-8 text-muted-foreground">
            No chat history found. Start a conversation with the avatar!
        </div>
    {:else}
        <div class="grid gap-4">
            {#each sessions as session (session.id)}
                <div
                    transition:fade
                    class="bg-white border rounded-lg shadow-sm hover:shadow-md transition-shadow overflow-hidden"
                >
                    <div class="flex items-center gap-3 p-4">
                        <div class="flex items-center h-full">
                            <input
                                type="checkbox"
                                class="h-4 w-4 rounded border-gray-300 text-primary focus:ring-primary cursor-pointer accent-primary"
                                checked={selectedSessions.has(session.id)}
                                onchange={(e) =>
                                    toggleSelection(
                                        session.id,
                                        e.currentTarget.checked,
                                    )}
                                onclick={(e) => e.stopPropagation()}
                            />
                        </div>

                        <div
                            class="flex-1 flex items-center justify-between overflow-hidden"
                        >
                            <div
                                class="flex items-center gap-4 overflow-hidden flex-1 cursor-pointer outline-none focus:ring-2 focus:ring-primary/20 rounded-md p-1 -m-1"
                                onclick={() => toggleExpand(session.id)}
                                role="button"
                                tabindex="0"
                                onkeydown={(e) => {
                                    if (e.key === "Enter" || e.key === " ") {
                                        e.preventDefault();
                                        toggleExpand(session.id);
                                    }
                                }}
                            >
                                <div
                                    class="p-2 bg-primary/10 rounded-full text-primary shrink-0"
                                >
                                    <MessageSquare class="w-5 h-5" />
                                </div>
                                <div class="min-w-0">
                                    <h3
                                        class="font-medium truncate"
                                        title={session.title}
                                    >
                                        {session.title || "Untitled Chat"}
                                    </h3>
                                    <div
                                        class="flex items-center gap-2 text-sm text-muted-foreground"
                                    >
                                        <Calendar class="w-3 h-3" />
                                        <span
                                            >{formatDate(
                                                session.updated_at,
                                            )}</span
                                        >
                                    </div>
                                </div>
                                {#if expandedSessionId === session.id}
                                    <ChevronUp
                                        class="w-4 h-4 text-muted-foreground ml-2"
                                    />
                                {:else}
                                    <ChevronDown
                                        class="w-4 h-4 text-muted-foreground ml-2"
                                    />
                                {/if}
                            </div>

                            <div class="flex items-center gap-2 shrink-0 ml-4">
                                <Button
                                    variant="outline"
                                    size="sm"
                                    onclick={() => openSession(session.id)}
                                >
                                    Resume
                                </Button>
                                <Button
                                    variant="ghost"
                                    size="icon"
                                    class="text-destructive hover:text-destructive hover:bg-destructive/10"
                                    onclick={() => deleteSession(session.id)}
                                    title="Delete Session"
                                >
                                    <Trash2 class="w-4 h-4" />
                                </Button>
                            </div>
                        </div>
                    </div>

                    {#if expandedSessionId === session.id}
                        <div
                            transition:slide
                            class="border-t bg-gray-50 p-4 max-h-96 overflow-y-auto"
                        >
                            {#if loadingMessages[session.id]}
                                <div class="flex justify-center p-4">
                                    <div
                                        class="animate-spin rounded-full h-6 w-6 border-b-2 border-primary"
                                    ></div>
                                </div>
                            {:else if sessionMessages[session.id]}
                                <div class="space-y-4">
                                    {#each sessionMessages[session.id] as msg}
                                        <div class="flex flex-col gap-1">
                                            <span
                                                class="text-xs font-bold uppercase text-muted-foreground"
                                            >
                                                {msg.role}
                                            </span>
                                            <div
                                                class="text-sm whitespace-pre-wrap bg-white p-3 rounded border"
                                            >
                                                {msg.content}
                                            </div>
                                        </div>
                                    {/each}
                                </div>
                            {/if}
                        </div>
                    {/if}
                </div>
            {/each}
        </div>

        {#if hasMore}
            <div class="flex justify-center pt-4 pb-2">
                <Button
                    variant="outline"
                    onclick={() => loadSessions(false)}
                    disabled={isLoading}
                >
                    {#if isLoading}
                        <div
                            class="animate-spin rounded-full h-4 w-4 border-b-2 border-primary mr-2"
                        ></div>
                        Loading...
                    {:else}
                        Load More
                    {/if}
                </Button>
            </div>
        {/if}
    {/if}
</div>
