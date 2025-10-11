<script lang="ts">
    import { invoke } from "@tauri-apps/api/core";
    import { onMount } from "svelte";
    import ConfigForm from "$lib/components/ConfigForm.svelte";
    import BanditStatsPanel from "$lib/components/BanditStatsPanel.svelte";
    import Button from "$lib/components/ui/button/button.svelte";
    import CloseAppButton from "$lib/components/CloseAppButton.svelte";
    import WindowInfoPanel from "$lib/components/WindowInfoPanel.svelte";
    import ToolsManagement from "$lib/components/ToolsManagement.svelte";
    import DeveloperSection from "$lib/components/DeveloperSection.svelte";
    import { globalConfig } from "$lib/stores/globalConfig.svelte";
    import {
        X,
        Server,
        Settings,
        TestTube,
        TrendingUp,
        AppWindowIcon,
        Bot,
        BotOff,
        Wrench,
        MessageSquareTextIcon,
        Bird,
    } from "lucide-svelte";
    import AssistantEnabledIcon from "$lib/components/AssistantEnabledIcon.svelte";
    import UnderConstructionSection from "$lib/components/UnderConstructionSection.svelte";

    let activeSection = $state("configuration");
    let showCloseModal = $state(false);
    let isAssistantEnabled = $derived(globalConfig.enable_background_tasks);

    // Lifecycle and Listeners
    onMount(() => {
        globalConfig.loadConfig();
        console.log({ globalConfig });
        invoke("create_avatar_window").catch((error) => {
            console.error("Failed to create avatar window:", error);
        });
    });
</script>

<main class="flex h-screen">
    <!-- Left Sidebar -->
    <div class="w-48 bg-gray-100 border-r border-gray-200 flex flex-col">
        <div class="relative px-4 pt-4 pb-0 border-b border-gray-200">
            <div
                class="relative flex items-center justify-between font-jersey15"
            >
                <h1 class="text-4xl text-primary">Loyca.ai</h1>
            </div>
            <div class="flex items-center gap-0.5">
                <AssistantEnabledIcon {isAssistantEnabled} />

                <p class="text-base text-muted-foreground font-pixelify">
                    AI companion
                </p>
            </div>

            <img
                src="/loyca/logo.png"
                alt="logo"
                class="absolute right-0 bottom-0 pointer-events-none z-2 w-14"
            />
        </div>

        <nav class="relative flex-1 p-4">
            <ul class="space-y-2">
                <li class="w-40 absolute bottom-4 left-4 overflow-auto">
                    <div class="border-b border-gray-300 w-full mb-4"></div>

                    <Button
                        variant="sidebar"
                        class={activeSection === "testing"
                            ? "bg-gray-200 font-bold"
                            : ""}
                        onclick={() => (activeSection = "testing")}
                    >
                        <TestTube class="w-4 h-4 mr-1" />

                        Developer
                    </Button>
                </li>
                <li>
                    <Button
                        variant="sidebar"
                        class={activeSection === "configuration"
                            ? "bg-gray-200 font-bold"
                            : ""}
                        onclick={() => (activeSection = "configuration")}
                    >
                        <Settings class="w-4 h-4 mr-1" />
                        Configuration
                    </Button>
                </li>
                <div class="border-b border-gray-300"></div>
                <li>
                    <Button
                        variant="sidebar"
                        class={activeSection === "window-info"
                            ? "bg-gray-200 font-bold"
                            : ""}
                        onclick={() => (activeSection = "window-info")}
                    >
                        <AppWindowIcon class="w-4 h-4 mr-1" />
                        Window Info
                    </Button>
                </li>
                <li>
                    <Button
                        variant="sidebar"
                        class={activeSection === "bandit"
                            ? "bg-gray-200 font-bold"
                            : ""}
                        onclick={() => (activeSection = "bandit")}
                    >
                        <TrendingUp class="w-4 h-4 mr-1" />
                        Assistant Stats
                    </Button>
                </li>
                <li>
                    <Button
                        variant="sidebar"
                        class={activeSection === "mcp"
                            ? "bg-gray-200 font-bold relative"
                            : "relative"}
                        onclick={() => (activeSection = "mcp")}
                    >
                        <div class="mr-4">
                            <Server class="absolute top-2 left-2 size-4" />
                            <Wrench class="absolute top-3 left-4 size-4" />
                        </div>
                        MCP/Tools
                    </Button>
                </li>
                <li>
                    <Button
                        variant="sidebar"
                        class={activeSection === "chat-history"
                            ? "bg-gray-200 font-bold"
                            : ""}
                        onclick={() => (activeSection = "chat-history")}
                    >
                        <MessageSquareTextIcon class="w-4 h-4 mr-1" />
                        Chat History
                    </Button>
                </li>
                <li>
                    <Button
                        variant="sidebar"
                        class={activeSection === "avatar-customization"
                            ? "bg-gray-200 font-bold"
                            : ""}
                        onclick={() => (activeSection = "avatar-customization")}
                    >
                        <Bird class="w-4 h-4 mr-1" />
                        Avatar
                    </Button>
                </li>
            </ul>
        </nav>
    </div>

    <!-- Main Content Area -->
    <div class="flex-1 flex flex-col overflow-hidden">
        <div class="flex-1 overflow-y-auto p-8">
            {#if activeSection === "configuration"}
                <CloseAppButton
                    bind:open={showCloseModal}
                    onOpenChange={(open) => (showCloseModal = open)}
                />

                <div class="max-w-4xl mx-auto space-y-4">
                    <div>
                        <h2 class="text-3xl font-bold tracking-tight mb-2">
                            Configuration
                        </h2>
                        <p class="text-muted-foreground mb-6">
                            Configure your AI settings and preferences
                        </p>
                    </div>

                    <ConfigForm />
                </div>
            {:else if activeSection === "testing"}
                <DeveloperSection />
            {:else if activeSection === "window-info"}
                <div class="max-w-6xl mx-auto space-y-8">
                    <WindowInfoPanel />
                </div>
            {:else if activeSection === "bandit"}
                <div class="max-w-4xl mx-auto space-y-8">
                    <BanditStatsPanel />
                </div>
            {:else if activeSection === "mcp"}
                <div class="max-w-3xl mx-auto space-y-8">
                    <ToolsManagement />
                </div>
            {:else if activeSection === "chat-history"}
                <div class="max-w-6xl mx-auto space-y-8">
                    <UnderConstructionSection
                        title="Chat History"
                        subtitle="Manage your chats and go back to old conversations."
                    />
                </div>
            {:else if activeSection === "avatar-customization"}
                <div class="max-w-6xl mx-auto space-y-8">
                    <UnderConstructionSection
                        title="Avatar Customization"
                        subtitle="Customize your avatar and make it unique."
                    />
                </div>
            {/if}
        </div>
    </div>
</main>
