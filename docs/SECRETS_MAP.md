# Secrets map

Public file. Names and procedures only, **never values**. Sources checked 2026-12-29. Names marked † are proposed here and fixed when the code is written.

## Rules

1. Service keys live only in Supabase Edge Function secrets (release-signing material: GitHub Actions secrets).
2. Nothing secret goes in the client app or the repository.
3. `.env.example` holds placeholders only; real `.env*` files are git-ignored.
4. User-supplied BYOK keys (only if ever approved) are stored only in the OS keychain.
5. Staging and production use separate projects and keys. Local development uses sandbox/test credentials, never live ones.
6. gitleaks runs in pre-commit and CI. Never paste secrets into chat, issues or logs.

Environments: **L** local dev, **St** staging, **P** production. "Edge" = Edge Function secret (locally, a git-ignored functions env file).

## Variables

| Variable | Purpose | Sensitivity | Owner | Permitted | Setup | Rotation |
|---|---|---|---|---|---|---|
| `SUPABASE_URL` | API endpoint | public | Supabase | client + Edge; L, St, P | Project settings | Changes only with a new project |
| `SUPABASE_PUBLISHABLE_KEY` | Client API key (`sb_publishable_…`; same role as the legacy anon key); data protected by RLS | public | Supabase | client + Edge; L, St, P | Settings > API Keys; see note 1 | Create a new key; ship app update before disabling the old one |
| `SUPABASE_SERVICE_ROLE_KEY` | Bypasses RLS | **secret** | Supabase | Edge only; L, St, P | Provided to Edge Functions; see note 1 | Move to a named secret key, then disable legacy |
| `STRIPE_SECRET_KEY` | Checkout, Portal, billing calls; use a restricted `rk_` key | **secret** | Stripe | Edge only; test in L/St, live in P | Dashboard > API keys; least permissions | Rotate key (old can stay valid up to 7 days), update Edge secret, verify logs |
| `STRIPE_WEBHOOK_SECRET` | Verify webhook signatures | **secret** | Stripe | Edge only; one per endpoint/environment | Create endpoint in Workbench > Webhooks; `stripe listen` for L | "Roll secret", delay old expiry up to 7 days, update Edge secret |
| `STRIPE_PUBLISHABLE_KEY` † | Client-side Stripe, only if needed (hosted Checkout may not) | public | Stripe | client; test L/St, live P | Dashboard > API keys | Rotate, then ship config |
| `STRIPE_PRICE_ID_*` † | Ultra price identifiers | public config | Stripe | Edge; per environment | Create Products and Prices | Create a new Price; update config |
| `ENTITLEMENT_SIGNING_KEY` † | Signs the cached, expiring entitlement record ([specs/ENTITLEMENTS.md](specs/ENTITLEMENTS.md)); the public key ships in the app | private key **secret**; public key public | Project | private: Edge only, separate per environment; public: client; L, St, P | Generate an asymmetric key pair; private part into Edge Function secrets | Ship an app update that accepts the new public key, then switch the Edge secret |
| `MISTRAL_API_KEY` † | Normal text models | **secret** | Mistral | Edge only; separate per environment | Provider console; set spend limit | Create new, update secret, revoke old |
| `ANTHROPIC_API_KEY` † | Smarter text model (Sonnet) | **secret** | Anthropic | Edge only; per environment | As above | As above |
| `OPENAI_API_KEY` † | Smarter text model (GPT); image candidate (PROPOSED) | **secret** | OpenAI | Edge only; per environment | As above | As above |
| `GOOGLE_AI_API_KEY` † | Speech and images (PROPOSED); may become a service-account credential, depending on the API chosen | **secret** | Google | Edge only; per environment | Separate from the Play service account; set budget alert | As above |
| `AZURE_SPEECH_KEY` † | Speech (PROPOSED: fallback) | **secret** | Microsoft Azure | Edge only; per environment | Speech resource | Two keys: switch to the second, regenerate the first |
| `BFL_API_KEY` † | Images (PROPOSED candidate only) | **secret** | Black Forest Labs | Edge only; per environment | Only if chosen | Create new, update secret, revoke old |
| `PAGE_SIGNING_KEY` † | Signs checked AI-written pages ([specs/SECURITY.md](specs/SECURITY.md) §4.1); the public key ships in the app | private key **secret**; public key public | Project | private: Edge only, separate per environment; public: client | Generate an asymmetric key pair, separate from the entitlement key | See note 3 |
| `APPLE_IAP_ISSUER_ID` † | JWT issuer for App Store Server API | identifier, keep server-side | Apple | Edge; St, P | App Store Connect > Users and Access > Integrations | Fixed |
| `APPLE_IAP_KEY_ID` † | Identifies the In-App Purchase key | identifier, keep server-side | Apple | Edge; St, P | Same page > In-App Purchase | With the key |
| `APPLE_IAP_PRIVATE_KEY` † | `.p8` signing key | **secret** | Apple | Edge; St, P | Generate In-App Purchase key; download is offered once | Generate second key, deploy, revoke old |
| `APPLE_IAP_BUNDLE_ID` † | App being verified | public | Apple | Edge | From the iOS app | n/a |
| App Store Server Notifications URL (V2) | Refunds, renewals, revocations | public URL, not a secret | Apple | St (sandbox URL), P | Set in App Store Connect app information; verify every signed payload (JWS) | Change URL there |
| `GOOGLE_PLAY_SERVICE_ACCOUNT_JSON` † | Play Developer API purchase checks | **secret** | Google | Edge; St, P | Cloud service account; invite in Play Console with only the billing permissions needed (View financial data) | New key, deploy, disable old, delete; at least every 90 days |
| `GOOGLE_PLAY_PUBSUB_AUDIENCE` †, `..._PUSH_SA` † | Authenticate real-time developer notification pushes | config | Google | Edge; St, P | Create topic; grant `google-play-developer-notifications@system.gserviceaccount.com` Pub/Sub Publisher; authenticated push subscription; set topic in Play Console | Recreate subscription |
| `APPLE_SIWA_SERVICES_ID` †, `APPLE_SIWA_TEAM_ID` †, `APPLE_SIWA_KEY_ID` † | Sign in with Apple web flow | identifiers | Apple / Supabase Auth | provider config; St, P | Services ID with Supabase callback URL; create SIWA key | With the key |
| `APPLE_SIWA_PRIVATE_KEY` † | `.p8` that signs the client secret | **secret** | Apple | owner's secure store / CI only | Download once | Revoke and recreate if lost or exposed |
| `APPLE_SIWA_CLIENT_SECRET` † | Generated JWT | **secret** | Supabase Auth | provider config; St, P | Sign with the `.p8`, paste into Apple provider | **Expires: maximum 6 months.** Regenerate on a calendar reminder, e.g. every 5 months |
| `GOOGLE_OAUTH_CLIENT_ID` † | Google sign-in | public | Google / Supabase Auth | provider config; L, St, P | Google Auth Platform > Clients | New client only if needed |
| `GOOGLE_OAUTH_CLIENT_SECRET` † | Google sign-in | **secret** | Google / Supabase Auth | provider config only | Shown once at creation | Add secret, switch, disable old, delete (max two) |
| `SMTP_HOST`, `SMTP_PORT`, `SMTP_USER`, `SMTP_PASSWORD` † | Auth email | password **secret** | SMTP provider TBD | Supabase Auth SMTP settings; St, P | Verify sender domain; enter in Auth > SMTP; set rate limit | New credential, update settings, test email, revoke old |
| `TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` (**main** updater key) | Sign updates | **secret** | Project; made by the owner on his own computer | GitHub environment `release`, readable only by the signing job after the owner's approval; plus two offline copies held by the owner | The owner runs the commands in [specs/UPDATES.md](specs/UPDATES.md) §9 | See note 2 |
| `MANIFEST_SIGNING_PRIVATE_KEY`, `MANIFEST_SIGNING_PRIVATE_KEY_PASSWORD` (**manifest** key) | Sign the update manifests; can choose among files the main key has signed, not create one | **secret** | Project; made by the owner on his own computer | GitHub environments `release` and `stable`, each after the owner's approval; plus two offline copies | Same commands | See note 2 |
| **Spare** updater key and its password (no variable name: it is never in any environment) | Sign a rescue release and manifest if another key is lost or leaked | **secret** | Project; made by the owner | **Offline only**, two copies held by the owner; never on GitHub | Same commands, second pair, another password | See note 2 |
| Updater public keys: main (`plugins.updater.pubkey`), manifest, spare | Verify updates | public | Project | committed: main in `tauri.release.conf.json`, the others in the Rust code; both in every installed app | Paste the content of the `.pub` files | See note 2 |
| `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY` | macOS code signing (**placeholder**: needs paid account) | **secret** (identity name is not) | Apple | CI only | Developer ID certificate | Revoke and reissue |
| `APPLE_API_ISSUER`, `APPLE_API_KEY`, `APPLE_API_KEY_PATH` | Notarisation (**placeholder**) | key file **secret** | Apple | CI only | App Store Connect API key (separate from the IAP key) | New key, revoke old |
| `WINDOWS_CERTIFICATE` †, `WINDOWS_CERTIFICATE_PASSWORD` † or cloud-signing credentials | Windows signing (**placeholder**: method and vendor TBD) | **secret** | CA / signing service | CI only | After purchase approval | Per vendor; revoke if exposed |
| GitHub Actions secrets | Hold the CI-only rows above | **secret** | GitHub | release environment; not fork PRs | Settings > Secrets and variables; protected environment with approval | Overwrite after rotating at the source |

**Note 1.** Supabase states that legacy `anon` and `service_role` keys are deprecated in early 2027 (other pages have said end of 2026). A new project should use `sb_publishable_…` and named `sb_secret_…` keys from the start. Edge Functions then receive JSON objects `SUPABASE_PUBLISHABLE_KEYS` / `SUPABASE_SECRET_KEYS`; send these keys on the `apikey` header; `verify_jwt` does not authenticate the caller, so authorize in code. The client uses `SUPABASE_PUBLISHABLE_KEY`; the brief's "anon key" means this role. [Source](https://supabase.com/docs/guides/getting-started/migrating-to-new-api-keys) (2026-12-29).

**Note 2.** Only the owner has copies of the private updater keys and their passwords; GitHub keeps the main and manifest key as write-only secrets for the approved jobs. They never go into chat, an issue, the repository or an agent's hands. If the main or manifest key is lost or leaked, a release signed with the spare key replaces it; if main and spare are both lost, existing installs can never be updated and need a manual reinstall ([specs/UPDATES.md](specs/UPDATES.md) §4.1, PROPOSED, to be tested). Each key has one role: main signs program files, manifest signs manifests; the app refuses the reverse. Every change goes through a hand-over release that stays at the old address for good, so that computers which were off can follow (UPDATES §4.1; to be tested before release). [Source](https://v2.tauri.app/plugin/updater/) (2026-12-29).

**Note 3.** Page-signing key rotation (PROPOSED). Each page stores the key ID of its signature, and the app holds a list of public keys by ID. (1) Generate a new pair with a new key ID. (2) Release an app that accepts the new public key as well as the old ones. (3) After users have had time to update, set the new private key and key ID in the Edge secrets; older apps cannot show pages signed with it until updated. (4) Keep old public keys so stored pages still verify. If a private key leaked: switch at once without waiting, and release an app that marks that key ID withdrawn; its pages are no longer shown or re-checked.

## If a secret leaks

1. **Revoke or rotate at the provider first.** No grace period for a compromised key.
2. Update the Edge/CI/provider secret, redeploy, and test.
3. Check provider logs and billing for misuse; for Supabase or signing keys also check data access and published releases.
4. Remove the value from files and history. History rewriting does not un-leak it, and a force-push needs owner approval.
5. Tell the owner at once; assess user notification duties.
6. Record date, secret name (not value), cause and fix; add a gitleaks rule if it slipped through.

## Sources (checked 2026-12-29)

- Stripe: [keys](https://docs.stripe.com/keys), [webhooks](https://docs.stripe.com/webhooks)
- Apple: [server API keys](https://developer.apple.com/documentation/appstoreserverapi/creating-api-keys-to-authorize-api-requests), [client secret](https://developer.apple.com/documentation/accountorganizationaldatasharing/creating-a-client-secret)
- Supabase: [Apple sign-in](https://supabase.com/docs/guides/auth/social-login/auth-apple), [SMTP](https://supabase.com/docs/guides/auth/auth-smtp)
- Google: [OAuth clients](https://support.google.com/cloud/answer/15549257), [Play billing setup](https://developer.android.com/google/play/billing/getting-ready), [key rotation](https://docs.cloud.google.com/iam/docs/key-rotation)

Not re-verified against a current page: the App Store Server Notifications URL setting, authenticated Pub/Sub push setup, Apple signing/notarisation variable names, and Windows signing. Check these before first use.
