/*
 * Copyright 2026 neopen (余一叶知秋尽)
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     `https://www.apache.org/licenses/LICENSE-2.0`
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

import { createApp, watch } from 'vue'
import { createPinia } from 'pinia'

import App from './App.vue'
import { locale, t } from './i18n'
import './styles/tokens.css'
import './styles/base.css'
import './styles/theme-light.css'

watch(
  locale,
  () => {
    document.title = t('app.documentTitle')
  },
  { immediate: true },
)

const app = createApp(App)
app.use(createPinia())
app.mount('#app')
