<script lang="ts">
  import { appInfo } from "../lib/commands";
</script>

<main>
  <h1>Tabula Desktop</h1>
  <p>Scaffold placeholder. No product interface yet.</p>
  <p role="status">
    {#await appInfo()}
      Asking the app for its version…
    {:then info}
      Version {info.version}, {info.profile} build.
    {:catch}
      The app_info command is not available (this page must run inside the desktop app).
    {/await}
  </p>
</main>
