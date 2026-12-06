<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
    import { onMount } from "svelte";

  let time = $state("");

  async function get_time() {
    time = await invoke("get_time");
  }

  onMount(() => {
    get_time()
  });
</script>

<main class="container">
  <div>{time}</div>
</main>

<style>
:root {
  font-family: Inter, Avenir, Helvetica, Arial, sans-serif;
  font-size: 16px;
  line-height: 24px;
  font-weight: 400;

  color: #0f0f0f;
  background-color: #f6f6f6;

  font-synthesis: none;
  text-rendering: optimizeLegibility;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
  -webkit-text-size-adjust: 100%;
}

.container {
  margin: 0;
  padding-top: 10vh;
  display: flex;
  flex-direction: column;
  justify-content: center;
  text-align: center;
}
</style>
