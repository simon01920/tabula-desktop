<!-- Tabula's own backdrop: sheets of squared and ruled school paper on a soft wall. -->
<div aria-hidden="true">
  <svg viewBox="0 0 1440 900" preserveAspectRatio="xMidYMid slice">
    <defs>
      <pattern id="squared" width="22" height="22" patternUnits="userSpaceOnUse"><path d="M22 0H0V22" fill="none" stroke="var(--rule)" /></pattern>
      <pattern id="ruled" width="22" height="28" patternUnits="userSpaceOnUse"><path d="M0 28H22" stroke="var(--rule)" stroke-width="1.4" /></pattern>
    </defs>
    <g transform="rotate(-14 150 640)">
      <rect x="-120" y="420" width="470" height="640" rx="26" fill="var(--sheet)" />
      <rect x="-120" y="420" width="470" height="640" rx="26" fill="url(#squared)" />
    </g>
    <g transform="rotate(11 1250 240)">
      <rect x="1010" y="-150" width="520" height="690" rx="26" fill="var(--sheet)" />
      <rect x="1010" y="-150" width="520" height="690" rx="26" fill="url(#ruled)" />
    </g>
  </svg>
</div>

<style>
  div { position: fixed; inset: 0; z-index: -1; overflow: hidden; }
  svg { width: 100%; height: 100%; display: block; }
  :global(.solid) svg { display: none; }
  @media (forced-colors: active) { svg { display: none; } }
</style>
