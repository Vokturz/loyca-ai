# Svelte 5 Frontend Architecture

## Overview

The frontend is built with **Svelte 5** (using runes) and **SvelteKit** for routing. It communicates with the Rust backend via Tauri's IPC system.

## Key Technologies

- **Svelte 5**: Reactive UI framework with runes (`$state`, `$derived`, `$effect`)
- **SvelteKit**: Full-stack framework (used for routing only)
- **Tailwind CSS 4**: Utility-first CSS framework
- **TypeScript**: Type-safe JavaScript
- **bits-ui**: Accessible UI primitives
- **lucide-svelte**: Icon library
- **marked**: Markdown rendering (for chat)

## Project Structure

```
src/
├── routes/                     # SvelteKit routing
│   ├── +layout.svelte          # Root layout
│   ├── +layout.ts              # Root layout config
│   ├── +page.svelte            # Main config page (/)
│   └── avatar/                 # Avatar window route
│       ├── +layout.svelte      # Avatar layout
│       ├── +page.svelte        # Avatar UI
│       └── +page.ts            # Avatar page config
├── lib/
│   ├── components/             # Reusable Svelte components
│   │   ├── ui/                 # Base UI components (buttons, inputs, etc.)
│   │   ├── chat/               # Chat-related components
│   │   ├── config/             # Configuration components
│   │   └── ...                 # Feature-specific components
│   ├── stores/                 # Svelte stores (global state)
│   ├── types/                  # TypeScript type definitions
│   │   └── types.ts            # Shared types
│   └── utils/                  # Utility functions
│       └── utils.ts            # Helper functions
├── app.css                     # Global styles (Tailwind)
└── app.html                    # HTML template
```

## Svelte 5 Runes

Svelte 5 uses **runes** instead of the old reactive declarations.

### State

```svelte
<script lang="ts">
  // Reactive state
  let count = $state(0);
  
  function increment() {
    count++; // Automatically triggers reactivity
  }
</script>

<button onclick={increment}>
  Count: {count}
</button>
```

### Derived State

```svelte
<script lang="ts">
  let count = $state(0);
  
  // Automatically recomputes when count changes
  let doubled = $derived(count * 2);
  let isEven = $derived(count % 2 === 0);
</script>

<p>Doubled: {doubled}</p>
<p>Is even: {isEven}</p>
```

### Effects

```svelte
<script lang="ts">
  let value = $state('');
  
  // Runs whenever value changes
  $effect(() => {
    console.log('Value changed:', value);
    
    // Cleanup function
    return () => {
      console.log('Cleanup');
    };
  });
</script>
```

### Props

```svelte
<script lang="ts">
  interface Props {
    title: string;
    count?: number;
  }
  
  let { title, count = 0 }: Props = $props();
</script>

<h1>{title}</h1>
<p>Count: {count}</p>
```

**Usage**:
```svelte
<MyComponent title="Hello" count={5} />
```

## Tauri Integration

### Invoking Backend Commands

```typescript
import { invoke } from '@tauri-apps/api/core';

// Simple command
const result = await invoke<string>('simple_command');

// Command with parameters
interface MyResponse {
  data: string;
  count: number;
}

const response = await invoke<MyResponse>('my_command', {
  param1: 'value',
  param2: 42,
});
```

### Event Listening

```typescript
import { listen } from '@tauri-apps/api/event';

// Listen to events from backend
const unlisten = await listen<string>('chat-chunk', (event) => {
  console.log('Received chunk:', event.payload);
});

// Cleanup
unlisten();
```

**In Svelte Component**:
```svelte
<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { onMount } from 'svelte';
  
  let chunks = $state<string[]>([]);
  
  onMount(() => {
    const unlisten = listen<string>('chat-chunk', (event) => {
      chunks.push(event.payload);
    });
    
    return () => {
      unlisten.then(fn => fn());
    };
  });
</script>

{#each chunks as chunk}
  <p>{chunk}</p>
{/each}
```

### Emitting Events

```typescript
import { emit } from '@tauri-apps/api/event';

await emit('user-action', { action: 'accept' });
```

## Component Patterns

### 1. Basic Component

```svelte
<!-- src/lib/components/MyComponent.svelte -->
<script lang="ts">
  interface Props {
    title: string;
    onSave?: (data: string) => void;
  }
  
  let { title, onSave }: Props = $props();
  let inputValue = $state('');
  
  function handleSave() {
    onSave?.(inputValue);
    inputValue = '';
  }
</script>

<div class="my-component">
  <h2>{title}</h2>
  <input bind:value={inputValue} />
  <button onclick={handleSave}>Save</button>
</div>

<style>
  .my-component {
    padding: 1rem;
    border: 1px solid #ccc;
  }
</style>
```

### 2. Async Data Loading

```svelte
<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  
  let data = $state<string[] | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);
  
  onMount(async () => {
    try {
      data = await invoke<string[]>('fetch_data');
    } catch (err) {
      error = String(err);
    } finally {
      loading = false;
    }
  });
</script>

{#if loading}
  <p>Loading...</p>
{:else if error}
  <p class="error">{error}</p>
{:else if data}
  <ul>
    {#each data as item}
      <li>{item}</li>
    {/each}
  </ul>
{/if}
```

### 3. Form Handling

```svelte
<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  
  let formData = $state({
    name: '',
    email: '',
  });
  
  let submitting = $state(false);
  let success = $state(false);
  
  async function handleSubmit(event: SubmitEvent) {
    event.preventDefault();
    submitting = true;
    
    try {
      await invoke('save_user', { user: formData });
      success = true;
    } catch (err) {
      console.error(err);
    } finally {
      submitting = false;
    }
  }
</script>

<form onsubmit={handleSubmit}>
  <input
    type="text"
    bind:value={formData.name}
    placeholder="Name"
    required
  />
  <input
    type="email"
    bind:value={formData.email}
    placeholder="Email"
    required
  />
  <button type="submit" disabled={submitting}>
    {submitting ? 'Saving...' : 'Save'}
  </button>
  
  {#if success}
    <p class="success">Saved successfully!</p>
  {/if}
</form>
```

## State Management

### Svelte Stores

For global state, use Svelte stores:

```typescript
// src/lib/stores/config.ts
import { writable } from 'svelte/store';

export interface Config {
  chatModel: string;
  visionModel: string;
  apiKey: string;
}

export const config = writable<Config>({
  chatModel: '',
  visionModel: '',
  apiKey: '',
});
```

**Usage in Component**:
```svelte
<script lang="ts">
  import { config } from '$lib/stores/config';
  
  // Automatically subscribes/unsubscribes
  $: currentModel = $config.chatModel;
  
  function updateModel(model: string) {
    config.update(c => ({ ...c, chatModel: model }));
  }
</script>

<p>Current model: {currentModel}</p>
<button onclick={() => updateModel('gpt-4')}>
  Use GPT-4
</button>
```

### Local Storage Persistence

```typescript
// src/lib/stores/config.ts
import { writable } from 'svelte/store';
import { browser } from '$app/environment';

function createPersistedStore<T>(key: string, initialValue: T) {
  const stored = browser ? localStorage.getItem(key) : null;
  const initial = stored ? JSON.parse(stored) : initialValue;
  
  const store = writable<T>(initial);
  
  store.subscribe(value => {
    if (browser) {
      localStorage.setItem(key, JSON.stringify(value));
    }
  });
  
  return store;
}

export const userPreferences = createPersistedStore('preferences', {
  theme: 'dark',
  fontSize: 14,
});
```

## Styling

### Tailwind CSS

Global styles and Tailwind setup in `src/app.css`:

```css
@import 'tailwindcss';

/* Custom styles */
.btn-primary {
  @apply bg-blue-500 hover:bg-blue-600 text-white px-4 py-2 rounded;
}
```

**Usage**:
```svelte
<button class="bg-blue-500 hover:bg-blue-600 text-white px-4 py-2 rounded">
  Click me
</button>

<!-- Or use custom class -->
<button class="btn-primary">
  Click me
</button>
```

### Component-Scoped Styles

```svelte
<style>
  .my-component {
    /* Only applies to this component */
    background: white;
    padding: 1rem;
  }
  
  /* Global styles (not recommended in components) */
  :global(.global-class) {
    color: red;
  }
</style>
```

### Dark Mode

```svelte
<div class="bg-white dark:bg-gray-900 text-black dark:text-white">
  Content adapts to theme
</div>
```

## Routing

### Pages

SvelteKit uses file-based routing:

```
src/routes/
├── +page.svelte           # /
├── about/
│   └── +page.svelte       # /about
└── settings/
    └── +page.svelte       # /settings
```

### Layouts

```svelte
<!-- src/routes/+layout.svelte -->
<script lang="ts">
  import '../app.css';
</script>

<div class="app">
  <header>
    <nav>
      <!-- Navigation -->
    </nav>
  </header>
  
  <main>
    <slot /> <!-- Child pages rendered here -->
  </main>
  
  <footer>
    <!-- Footer -->
  </footer>
</div>
```

### Navigation

```svelte
<script lang="ts">
  import { goto } from '$app/navigation';
</script>

<a href="/about">About</a>

<!-- Programmatic navigation -->
<button onclick={() => goto('/settings')}>
  Go to Settings
</button>
```

## UI Components

### Using bits-ui

```svelte
<script lang="ts">
  import { Button, Dialog } from 'bits-ui';
  
  let open = $state(false);
</script>

<Dialog.Root bind:open>
  <Dialog.Trigger>
    <Button.Root>Open Dialog</Button.Root>
  </Dialog.Trigger>
  
  <Dialog.Portal>
    <Dialog.Overlay />
    <Dialog.Content>
      <Dialog.Title>Dialog Title</Dialog.Title>
      <Dialog.Description>
        Dialog description
      </Dialog.Description>
      <Dialog.Close>Close</Dialog.Close>
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>
```

### Icons

```svelte
<script lang="ts">
  import { Settings, User, X } from 'lucide-svelte';
</script>

<Settings size={24} />
<User class="text-blue-500" />
<X />
```

## Chat Interface Example

```svelte
<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount } from 'svelte';
  import { marked } from 'marked';
  
  interface Message {
    role: 'user' | 'assistant';
    content: string;
  }
  
  let messages = $state<Message[]>([]);
  let input = $state('');
  let streaming = $state(false);
  
  onMount(() => {
    const unlisten = listen<string>('chat-chunk', (event) => {
      if (messages.length === 0 || messages[messages.length - 1].role === 'user') {
        messages.push({ role: 'assistant', content: event.payload });
      } else {
        messages[messages.length - 1].content += event.payload;
      }
    });
    
    return () => {
      unlisten.then(fn => fn());
    };
  });
  
  async function sendMessage() {
    if (!input.trim()) return;
    
    messages.push({ role: 'user', content: input });
    input = '';
    streaming = true;
    
    try {
      await invoke('send_chat_message', { message: input });
    } finally {
      streaming = false;
    }
  }
</script>

<div class="chat-container">
  <div class="messages">
    {#each messages as message}
      <div class="message message-{message.role}">
        {@html marked(message.content)}
      </div>
    {/each}
  </div>
  
  <form onsubmit={(e) => { e.preventDefault(); sendMessage(); }}>
    <input
      bind:value={input}
      placeholder="Type a message..."
      disabled={streaming}
    />
    <button type="submit" disabled={streaming}>
      Send
    </button>
  </form>
</div>
```

## TypeScript Types

### Shared Types

```typescript
// src/lib/types/types.ts
export interface Screenshot {
  id: string;
  image_path: string;
  description: string;
  category: string;
  keywords: string;
  timestamp: number;
}

export interface UserIntention {
  id: string;
  intention: string;
  state: string;
  keywords: string;
  timestamp: number;
}

export type UserState =
  | 'flowing'
  | 'struggling'
  | 'idle'
  | 'focused'
  | 'learning'
  | 'communicating'
  | 'entertaining';
```

**Usage**:
```svelte
<script lang="ts">
  import type { Screenshot } from '$lib/types/types';
  import { invoke } from '@tauri-apps/api/core';
  
  let screenshots = $state<Screenshot[]>([]);
  
  async function loadScreenshots() {
    screenshots = await invoke<Screenshot[]>('get_recent_screenshots');
  }
</script>
```

## Best Practices

### 1. Component Organization

- Keep components small and focused
- Extract reusable logic into utility functions
- Use composition over inheritance

### 2. Performance

- Use `$derived` for computed values (automatically memoized)
- Avoid heavy computations in templates
- Use `{#key}` to reset component state when needed

### 3. Accessibility

- Use semantic HTML
- Add ARIA labels where needed
- Test keyboard navigation
- Use bits-ui for accessible primitives

### 4. Error Handling

Always handle errors from Tauri commands:
```svelte
<script lang="ts">
  async function handleAction() {
    try {
      await invoke('risky_command');
    } catch (err) {
      console.error('Command failed:', err);
      // Show error to user
    }
  }
</script>
```

## Debugging

### Svelte DevTools

Install browser extension for Svelte debugging.

### Console Logging

```svelte
<script lang="ts">
  let value = $state(0);
  
  $effect(() => {
    console.log('Value changed:', value);
  });
</script>
```

### Tauri DevTools

```bash
# Open DevTools in dev mode
pnpm tauri dev
# Then right-click → Inspect Element
```

## Related Documentation

- `docs/RUST_BACKEND.md` - Backend architecture
- `AGENT.md` - Overall project guide
- [Svelte 5 Docs](https://svelte.dev/docs/svelte/overview)
- [SvelteKit Docs](https://kit.svelte.dev/docs)
- [Tauri Docs](https://tauri.app/)

---

**Last Updated**: 2026-01-17
