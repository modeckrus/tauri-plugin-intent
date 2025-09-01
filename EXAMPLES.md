# Quick Examples

This file contains quick copy-paste examples for common use cases.

## Basic Setup

### Cargo.toml
```toml
[dependencies]
tauri-plugin-intent = { git = "https://github.com/your-repo/tauri-plugin-intent" }
```

### main.rs
```rust
fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_intent::init())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

### capabilities/default.json
```json
{
  "identifier": "default",
  "description": "Capability for the main window",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "intent:default"
  ]
}
```

## JavaScript/TypeScript Examples

### Phone Dialer
```typescript
import { openPhoneDialer } from '@tauri-apps/plugin-intent';

// Simple phone dialer
const result = await openPhoneDialer('+1234567890');
if (!result.success) {
  console.error('Error:', result.error);
}
```

### Open URL
```typescript
import { openUrl } from '@tauri-apps/plugin-intent';

const result = await openUrl('https://example.com');
```

### Send Email
```typescript
import { sendEmail } from '@tauri-apps/plugin-intent';

const result = await sendEmail({
  to: ['recipient@example.com'],
  subject: 'Hello from Tauri!',
  body: 'This is a test email.'
});
```

### Send SMS
```typescript
import { sendSms } from '@tauri-apps/plugin-intent';

const result = await sendSms('+1234567890', 'Hello from Tauri!');
```

### Custom Intent
```typescript
import { openIntent } from '@tauri-apps/plugin-intent';

const result = await openIntent({
  action: 'android.intent.action.VIEW',
  data: 'geo:37.7749,-122.4194?q=San+Francisco',
  flags: ['FLAG_ACTIVITY_NEW_TASK']
});
```

## Leptos Examples

### Setup Dependencies
```toml
[dependencies]
leptos = { version = "0.8", features = ["csr"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
serde-wasm-bindgen = "0.6"
wasm-bindgen = "0.2"
js-sys = "0.3"
```

### Phone Dialer Component
```rust
use leptos::task::spawn_local;
use leptos::{ev::SubmitEvent, prelude::*};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    async fn invoke(cmd: &str, args: JsValue) -> JsValue;
}

#[derive(Serialize, Deserialize)]
struct OpenIntentArgs {
    payload: OpenIntentPayload,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct OpenIntentPayload {
    action: String,
    data: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct OpenIntentResponse {
    success: bool,
    error: Option<String>,
}

#[component]
pub fn PhoneDialer() -> impl IntoView {
    let (phone_number, set_phone_number) = signal(String::new());
    let (message, set_message) = signal(String::new());

    let open_dialer = move |ev: SubmitEvent| {
        ev.prevent_default();
        spawn_local(async move {
            let number = phone_number.get_untracked();
            if number.is_empty() { return; }

            let payload = OpenIntentPayload {
                action: "android.intent.action.VIEW".to_string(),
                data: Some(format!("tel:{}", number)),
            };

            let args = serde_wasm_bindgen::to_value(&OpenIntentArgs { payload }).unwrap();

            match serde_wasm_bindgen::from_value::<OpenIntentResponse>(
                invoke("plugin:intent|open_intent", args).await,
            ) {
                Ok(response) => {
                    if response.success {
                        set_message.set("Phone dialer opened!".to_string());
                    } else {
                        set_message.set(format!("Error: {}", 
                            response.error.unwrap_or("Unknown".to_string())));
                    }
                }
                Err(e) => {
                    set_message.set(format!("Failed: {:?}", e));
                }
            }
        });
    };

    view! {
        <div>
            <h3>"Phone Dialer"</h3>
            <form on:submit=open_dialer>
                <input
                    type="tel"
                    placeholder="Enter phone number..."
                    prop:value=phone_number
                    on:input=move |ev| set_phone_number.set(event_target_value(&ev))
                />
                <button type="submit">"Open Dialer"</button>
            </form>
            <p>{move || message.get()}</p>
        </div>
    }
}
```

## React Examples

### Phone Dialer Hook
```tsx
import { useState } from 'react';
import { openPhoneDialer } from '@tauri-apps/plugin-intent';

export function usePhoneDialer() {
  const [loading, setLoading] = useState(false);
  const [message, setMessage] = useState('');

  const openDialer = async (phoneNumber: string) => {
    if (!phoneNumber.trim()) return;
    
    setLoading(true);
    try {
      const result = await openPhoneDialer(phoneNumber);
      if (result.success) {
        setMessage('Phone dialer opened successfully!');
      } else {
        setMessage(`Error: ${result.error}`);
      }
    } catch (error) {
      setMessage(`Failed to open dialer: ${error}`);
    } finally {
      setLoading(false);
    }
  };

  return { openDialer, loading, message };
}
```

### Phone Dialer Component
```tsx
import React, { useState } from 'react';
import { usePhoneDialer } from './usePhoneDialer';

export function PhoneDialer() {
  const [phoneNumber, setPhoneNumber] = useState('');
  const { openDialer, loading, message } = usePhoneDialer();

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    openDialer(phoneNumber);
  };

  return (
    <div>
      <h3>Phone Dialer</h3>
      <form onSubmit={handleSubmit}>
        <input
          type="tel"
          value={phoneNumber}
          onChange={(e) => setPhoneNumber(e.target.value)}
          placeholder="Enter phone number..."
          disabled={loading}
        />
        <button type="submit" disabled={loading || !phoneNumber.trim()}>
          {loading ? 'Opening...' : 'Open Dialer'}
        </button>
      </form>
      {message && <p>{message}</p>}
    </div>
  );
}
```

## Vue Examples

### Composition API
```vue
<template>
  <div>
    <h3>Phone Dialer</h3>
    <form @submit.prevent="openDialer">
      <input
        v-model="phoneNumber"
        type="tel"
        placeholder="Enter phone number..."
        :disabled="loading"
      />
      <button type="submit" :disabled="loading || !phoneNumber.trim()">
        {{ loading ? 'Opening...' : 'Open Dialer' }}
      </button>
    </form>
    <p v-if="message">{{ message }}</p>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { openPhoneDialer } from '@tauri-apps/plugin-intent';

const phoneNumber = ref('');
const loading = ref(false);
const message = ref('');

const openDialer = async () => {
  if (!phoneNumber.value.trim()) return;
  
  loading.value = true;
  message.value = '';
  
  try {
    const result = await openPhoneDialer(phoneNumber.value);
    if (result.success) {
      message.value = 'Phone dialer opened successfully!';
    } else {
      message.value = `Error: ${result.error}`;
    }
  } catch (error) {
    message.value = `Failed to open dialer: ${error}`;
  } finally {
    loading.value = false;
  }
};
</script>
```

## Android Permissions

Add these to your `AndroidManifest.xml` as needed:

```xml
<!-- For phone calls -->
<uses-permission android:name="android.permission.CALL_PHONE" />

<!-- For SMS -->
<uses-permission android:name="android.permission.SEND_SMS" />

<!-- For camera -->
<uses-permission android:name="android.permission.CAMERA" />

<!-- For location -->
<uses-permission android:name="android.permission.ACCESS_FINE_LOCATION" />
```

## Common Intent Actions

```typescript
// Phone dialer
{ action: 'android.intent.action.VIEW', data: 'tel:+1234567890' }

// Phone call (requires CALL_PHONE permission)
{ action: 'android.intent.action.CALL', data: 'tel:+1234567890' }

// SMS
{ action: 'android.intent.action.VIEW', data: 'sms:+1234567890' }

// Email
{ action: 'android.intent.action.VIEW', data: 'mailto:test@example.com' }

// Web browser
{ action: 'android.intent.action.VIEW', data: 'https://example.com' }

// Maps
{ action: 'android.intent.action.VIEW', data: 'geo:37.7749,-122.4194' }

// Share text
{
  action: 'android.intent.action.SEND',
  mimeType: 'text/plain',
  extras: { 'android.intent.extra.TEXT': 'Hello World!' }
}

// Camera
{ action: 'android.intent.action.IMAGE_CAPTURE' }
```

## Error Handling Best Practices

```typescript
async function safeOpenIntent(options: OpenIntentOptions) {
  try {
    const result = await openIntent(options);
    
    if (result.success) {
      console.log('Intent opened successfully');
      return true;
    } else {
      console.error('Intent failed:', result.error);
      // Show user-friendly error message
      showToast(`Unable to open: ${result.error}`);
      return false;
    }
  } catch (error) {
    console.error('Unexpected error:', error);
    showToast('An unexpected error occurred');
    return false;
  }
}
```

## Testing

```typescript
// Mock for testing
const mockOpenIntent = jest.fn().mockResolvedValue({ success: true });
jest.mock('@tauri-apps/plugin-intent', () => ({
  openIntent: mockOpenIntent,
  openPhoneDialer: (number: string) => mockOpenIntent({
    action: 'android.intent.action.VIEW',
    data: `tel:${number}`
  })
}));
```
