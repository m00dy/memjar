# Copilot Instructions for This Repository

## Project Overview

This is a desktop application built with:

- Tauri (Rust backend)
- React + Vite (frontend)
- TypeScript

The app uses Tauri as a secure bridge between the frontend and system-level Rust APIs.

---

## Architecture Rules

- Frontend (React) must NEVER access system APIs directly
- All system interactions must go through Tauri commands (Rust)
- Use `invoke()` for frontend → backend communication
- Keep business logic in Rust when possible
- Keep UI logic in React
- Use DESIGN.MD for UI guidelines

---

## Folder Responsibilities

- `/src` → React frontend
- `/src-tauri` → Rust backend
- `/src-tauri/src` → Tauri commands and core logic

---

## Coding Standards

### React / TypeScript

- Use functional components only
- Use hooks (`useState`, `useEffect`)
- Avoid class components
- Prefer small reusable components
- Use async/await (no `.then()` chains)
- Strong typing required (no `any` unless unavoidable)
- Use DESIGN.MD for all things related to UI, that's our guideline.

### Rust (Tauri)

- Use idiomatic Rust
- Prefer `Result<T, E>` for error handling
- Avoid panics in production code
- Expose only necessary commands via `#[tauri::command]`
- Validate all inputs from frontend

---

## Tauri Communication Pattern

Frontend example:

```ts
import { invoke } from "@tauri-apps/api/core";

await invoke("my_command", { param: "value" });

#[tauri::command]
fn my_command(param: String) -> Result<String, String> {
    Ok(format!("Received: {}", param))
}

Security Constraints
NEVER suggest Node.js APIs (fs, path, etc.) in frontend
NEVER bypass Tauri IPC
Validate all user input in Rust
Do not expose unrestricted shell access
Dependency Rules
Minimize dependencies
Prefer native Rust crates over JS packages when possible
Avoid heavy frontend libraries unless necessary
Performance Guidelines
Keep Rust logic efficient and async where possible
Avoid blocking operations in Tauri commands
Use background tasks for heavy work
UI Guidelines
Use simple, clean UI
Prefer minimal design (no heavy frameworks unless specified)
Ensure responsiveness
What Copilot SHOULD Do
Generate Tauri commands in Rust
Generate matching invoke() calls in React
Suggest type-safe TypeScript code
Keep separation of concerns
What Copilot MUST NOT Do
Suggest Electron APIs
Suggest Node.js backend patterns
Mix frontend and backend responsibilities
Introduce insecure patterns
Example Task

When asked to:

"Save a file"

Copilot should:

Create a Rust command to handle file writing
Expose it via Tauri
Call it from React using invoke()
Notes
Assume cross-platform compatibility (macOS, Windows, Linux)
Code must be production-ready, not just demo-level

---

# ⚡ Why this works (important)

This file turns Copilot from “autocomplete” into a **constrained system designer**:

- Prevents it from suggesting **Electron / Node garbage**
- Forces **correct Tauri IPC patterns**
- Keeps your architecture clean as your repo scales

---

# 🧠 Pro move (what most devs don’t do)

Also add inline “anchor comments” in critical files:

### Example:

```ts
// Copilot: always use Tauri invoke for backend calls, never fetch local system APIs

## Testing Guidelines

Copilot must always generate testable, verifiable code.

---

## Testing Stack

- Frontend: Vitest + React Testing Library
- Backend (Rust): cargo test
- E2E: Playwright (preferred)

---

## General Rules

- Every non-trivial function must have tests
- Prefer unit tests over manual testing
- Avoid relying on real system state (filesystem, network)
- Use mocks/stubs where necessary
- Tests must be deterministic and repeatable

---

## Frontend Testing (React)

Use:

- Vitest
- @testing-library/react

### Rules

- Test behavior, not implementation
- Avoid testing internal state directly
- Prefer user interaction (clicks, typing)

### Example

```ts
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import MyComponent from "./MyComponent";

test("calls backend on button click", async () => {
  render(<MyComponent />);
  
  const button = screen.getByText("Submit");
  await userEvent.click(button);

  expect(true).toBe(true); // replace with real assertion
});

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
}));

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_my_command() {
        let result = my_command("test".into());
        assert!(result.is_ok());
    }
}

Rules for Rust
Test pure logic separately from Tauri bindings
Avoid testing UI-related behavior in Rust
Do not rely on OS-specific behavior unless mocked
End-to-End Testing (Playwright)

Use Playwright for full app testing.

Rules
Test critical flows only (login, file operations, IPC)
Avoid flaky selectors (use data-testid)
Do not rely on timing (setTimeout)
Example E2E
import { test, expect } from "@playwright/test";

test("basic app load", async ({ page }) => {
  await page.goto("http://localhost:1420");

  await expect(page.locator("text=Welcome")).toBeVisible();
});
IPC Testing Strategy

When testing frontend-backend interaction:

Mock invoke() in unit tests
Test real IPC only in E2E tests
What Copilot SHOULD Do
Generate tests alongside new functions
Suggest mocks for Tauri APIs
Keep tests minimal but meaningful
Cover edge cases (invalid input, empty input, errors)
What Copilot MUST NOT Do
Skip tests for important logic
Use real filesystem/network in unit tests
Write flaky or timing-dependent tests
Over-mock to the point tests are useless
Definition of Done

A feature is NOT complete unless:

Code compiles
Tests pass
Edge cases are covered

---

# ⚡ What this fixes (real problems)

Without this section, Copilot will:

- ❌ Call real `invoke()` in tests (breaks CI)
- ❌ Skip Rust tests entirely
- ❌ Write useless assertions (`expect(true).toBe(true)`)
- ❌ Ignore edge cases
- ❌ Create flaky E2E tests

With it, you get:

- ✅ Proper separation: unit vs IPC vs E2E  
- ✅ Mocked Tauri boundaries  
- ✅ Rust logic actually tested (rare but critical)  
- ✅ Production-grade confidence  

