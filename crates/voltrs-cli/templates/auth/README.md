# {{name}}

A [volt.rs](https://github.com/redstone-md/volt.rs) app with accounts: sign-up, password sign-in, server-side sessions and pages only some users may open.

```bash
npm run dev
```

The first account you create is the admin. Sign up a second one in a private window to see `/admin` answer 403.

| Feature | Where |
| --- | --- |
| Sign-up and sign-in actions with per-field validation errors | `server/auth/actions.rs`, `components/auth-form.tsx` (`useActionState`) |
| Argon2 password hashing off the async workers | `server/auth/users.rs` (`password-auth`) |
| Server-side sessions in an encrypted cookie, revocable per device | `server/auth/sessions.rs`, `app/dashboard/page.tsx` |
| Guards on loaders and actions (`signed_in`, `admin`) | `server/auth/guards.rs`, `server/account/mod.rs` |
| Redirect to sign-in before rendering | `middleware.ts` |
| 401 and 403 pages when a guard refuses a page | `app/unauthorized.tsx`, `app/forbidden.tsx` |

Users and sessions live in memory and are lost on restart; replace `UserStore` and `SessionStore` with a database.

## Production

Private cookies are encrypted with a key derived from `VOLT_SECRET`. Set it to 32 or more random bytes, and keep it stable: changing it signs everyone out.

```bash
npm run build
VOLT_SECRET="$(openssl rand -base64 48)" npm run start
```
