<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { getVersion } from "@tauri-apps/api/app";

  let version = "";
  let servers: string[] = [];
  let loading = true;
  let error: string | null = null;

  onMount(async () => {
    try {
      version = await getVersion();
      // Load servers from config
      servers = await invoke("list_servers");
      loading = false;
    } catch (e) {
      error = e instanceof Error ? e.message : "Unknown error";
      loading = false;
    }
  });
</script>

<main class="min-h-screen bg-gray-50">
  <div class="container mx-auto px-4 py-8">
    <div class="bg-white rounded-lg shadow-md p-6">
      <h1 class="text-3xl font-bold text-gray-900 mb-2">
        Kepler - Homelab Management
      </h1>
      <p class="text-gray-600 mb-6">Version {version}</p>

      {#if loading}
        <div class="text-center py-8">
          <div
            class="inline-block animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600"
          ></div>
          <p class="mt-4 text-gray-600">Loading...</p>
        </div>
      {:else if error}
        <div class="bg-red-50 border border-red-200 rounded-md p-4">
          <p class="text-red-800">Error: {error}</p>
        </div>
      {:else}
        <div>
          <h2 class="text-xl font-semibold text-gray-800 mb-4">Servers</h2>
          {#if servers.length === 0}
            <p class="text-gray-600">No servers configured</p>
          {:else}
            <ul class="space-y-2">
              {#each servers as server}
                <li class="bg-gray-50 rounded-md p-3">
                  <span class="font-medium text-gray-900">{server}</span>
                </li>
              {/each}
            </ul>
          {/if}
        </div>
      {/if}
    </div>
  </div>
</main>

<style>
  :global(body) {
    margin: 0;
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", "Roboto",
      "Oxygen", "Ubuntu", "Cantarell", "Fira Sans", "Droid Sans",
      "Helvetica Neue", sans-serif;
    -webkit-font-smoothing: antialiased;
    -moz-osx-font-smoothing: grayscale;
  }
</style>
