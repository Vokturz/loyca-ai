# Svelte 5 Frontend Architecture

## Architecture

**Stack**:
- **Framework**: Svelte 5 (Runes) + SvelteKit (Static Adapter)
- **Styling**: Tailwind CSS 4 (`@tailwindcss/vite`)
- **IPC**: Tauri v2 (`@tauri-apps/api`)
- **UI Libs**: `bits-ui` (Primitives), `lucide-svelte` (Icons)

**Constraint**: All components MUST use Svelte 5 Runes (`$state`, `$derived`, `$props`). Do NOT use the legacy Options API or `export let` syntax.

## Directory Map

| Path | Purpose |
|------|---------|
| `src/routes/` | File-based Routing (SvelteKit) |
| `src/routes/avatar/` | Separate Tauri Window (Floating UI) |
| `src/lib/components/` | Reusable UI Components |
| `src/lib/stores/` | Global State (Svelte Stores + Persistence) |
| `src/lib/utils/` | Shared Helpers |

## Code Patterns

### 1. Component State (Runes)

**Pattern**: Use `$state` for local state and `$props` for inputs.
```svelte
<script lang="ts">
  interface Props {
    initialCount?: number;
    onUpdate?: (n: number) => void;
  }

  let { initialCount = 0, onUpdate }: Props = $props();
  let count = $state(initialCount);
  let doubled = $derived(count * 2);

  function increment() {
    count += 1;
    onUpdate?.(count);
  }
</script>

<button onclick={increment}>
  Count: {count} (Double: {doubled})
</button>
```

### 2. Tauri IPC (Invoke)

**Pattern**: Import `invoke` from `@tauri-apps/api/core`.
**Reference**: Commands defined in `src-tauri/src/lib.rs`.
```typescript
import { invoke } from '@tauri-apps/api/core';

// Async/Await required
async function fetchData() {
    try {
        const data = await invoke<DataType>('command_name', { arg: 'value' });
        return data;
    } catch (err) {
        console.error("IPC Error:", err);
    }
}
```

### 3. Tauri Events (Listen)

**Pattern**: Listen in `onMount`, return cleanup function.
```svelte
<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { onMount } from 'svelte';

  let messages = $state<string[]>([]);

  onMount(() => {
    const unlistenPromise = listen<string>('chat-chunk', (e) => {
      messages.push(e.payload);
    });

    return () => {
      unlistenPromise.then(unlisten => unlisten());
    };
  });
</script>
```

### 4. Global State (Stores)

**Pattern**: Use `svelte/store` for cross-component state.
**Location**: `src/lib/stores/`
```typescript
import { writable } from 'svelte/store';
export const configStore = writable({ theme: 'dark' });
```
**Usage**:
```svelte
<script>
  import { configStore } from '$lib/stores/config';
</script>
<h1>Theme: {$configStore.theme}</h1>
```

## Key Components

### Avatar Window
**Path**: `src/routes/avatar/+page.svelte`
**Role**: Always-on-top, transparent floating agent.
**Special**: Uses `data-tauri-drag-region` for window movement.

### Chat Interface
**Role**: Main interaction point.
**Logic**: Streams tokens using `listen('chat-chunk')`. Renders Markdown.

## Styling Standards

1. **Tailwind 4**: Use utility classes.
2. **Dark Mode**: `dark:` prefix required for all color implementations.
3. **Scoped CSS**: Use `<style>` for complex animations or non-standard layouts only.

---
**Last Updated**: 2026-01-17
