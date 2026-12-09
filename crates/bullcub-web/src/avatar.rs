use bullcub_core::CosmeticId;
use leptos::prelude::*;

#[component]
pub fn BullCubAvatar(
    #[prop(into)] level: Signal<u32>,
    #[prop(into)] cosmetic: Signal<CosmeticId>,
    #[prop(default = 44)] size: u32,
) -> impl IntoView {
    let accent = move || match level.get() {
        l if l >= 5 => "#FF2A85",
        4 => "#FFD000",
        3 => "#00E5FF",
        _ => "#78F000",
    };

    view! {
        <svg
            width=size
            height=size
            viewBox="0 0 64 64"
            fill="none"
            aria-label="BullCub Rockstar Mascot"
            style="flex-shrink:0;display:block"
        >
            <rect x="2" y="2" width="60" height="60" rx="16" fill="#0f172a" />
            <rect x="1" y="1" width="58" height="58" rx="15" fill="#151B2E" stroke=accent stroke-width="2.5" />
            <circle cx="11" cy="11" r="1.5" fill=accent opacity="0.55" />
            <circle cx="16" cy="11" r="1.2" fill=accent opacity="0.35" />
            <circle cx="11" cy="16" r="1.2" fill=accent opacity="0.35" />
            <circle cx="52" cy="52" r="1.5" fill="#FF2A85" opacity="0.55" />

            <path d="M11 19C10 27 16 31 23 31H41C48 31 54 27 53 19" stroke="#E2E8F0" stroke-width="4.8" stroke-linecap="round" />
            <path d="M11 19C11 22 12 24 14 25.5" stroke="#00E5FF" stroke-width="2.2" stroke-linecap="round" />

            <path d="M13 28L18 32L14 35Z" fill="#B8734B" stroke="#0B0E17" stroke-width="1.5" />
            <path d="M51 28L46 32L50 35Z" fill="#B8734B" stroke="#0B0E17" stroke-width="1.5" />

            <rect x="16" y="22" width="32" height="29" rx="12" fill="#C68658" stroke="#0B0E17" stroke-width="2" />
            <path d="M25 22L29 14L33 20L37 15L39 22Z" fill="#1E2436" stroke="#0B0E17" stroke-width="1.4" stroke-linejoin="round" />

            {move || if cosmetic.get() == CosmeticId::Shades {
                view! {
                    <g>
                        <polygon points="18,30 30,30 29,37 19,37" fill="#0B0E17" stroke="#78F000" stroke-width="1.5" />
                        <polygon points="34,30 46,30 45,37 35,37" fill="#0B0E17" stroke="#78F000" stroke-width="1.5" />
                        <line x1="30" y1="32.5" x2="34" y2="32.5" stroke="#78F000" stroke-width="2" />
                        <line x1="20.5" y1="32.5" x2="25" y2="32.5" stroke="#00E5FF" stroke-width="1.5" stroke-linecap="round" />
                        <line x1="36.5" y1="32.5" x2="41" y2="32.5" stroke="#FF2A85" stroke-width="1.5" stroke-linecap="round" />
                    </g>
                }.into_any()
            } else {
                view! {
                    <g>
                        <path d="M21 29.5L29 31" stroke="#0B0E17" stroke-width="2.2" stroke-linecap="round" />
                        <path d="M35 30.5L43 28.5" stroke="#0B0E17" stroke-width="2.2" stroke-linecap="round" />
                        <circle cx="25.5" cy="34" r="2.7" fill="#0B0E17" />
                        <circle cx="38.5" cy="34" r="2.7" fill="#0B0E17" />
                        <circle cx="26.4" cy="33.1" r="0.9" fill="#FFFFFF" />
                        <circle cx="39.4" cy="33.1" r="0.9" fill="#FFFFFF" />
                    </g>
                }.into_any()
            }}

            <rect x="22" y="39" width="20" height="10" rx="5" fill="#E8B28D" stroke="#0B0E17" stroke-width="1.5" />
            <circle cx="27.5" cy="43" r="1.3" fill="#0B0E17" />
            <circle cx="36.5" cy="43" r="1.3" fill="#0B0E17" />
            <path d="M30 45.5C30 48.2 34 48.2 34 45.5" stroke="#FFD000" stroke-width="2" stroke-linecap="round" />

            {move || match cosmetic.get() {
                CosmeticId::Cap => view! {
                    <g>
                        <path d="M18 24C18 16 24 13 32 13C40 13 46 16 46 24H18Z" fill="#00E5FF" stroke="#0B0E17" stroke-width="1.8" />
                        <path d="M16 24H49" stroke="#FF2A85" stroke-width="3.2" stroke-linecap="round" />
                        <polygon points="32,15.5 34.5,19 32,20.5 33,22.5 29.5,19 32,18" fill="#FFD000" />
                    </g>
                }.into_any(),
                CosmeticId::Crown => view! {
                    <path d="M21 22L23.5 12L29 17L32 10L35 17L40.5 12L43 22H21Z" fill="#FFD000" stroke="#0B0E17" stroke-width="1.6" stroke-linejoin="round" />
                }.into_any(),
                CosmeticId::Headphones => view! {
                    <g>
                        <path d="M13 31C13 17 20 11 32 11C44 11 51 17 51 31" stroke="#78F000" stroke-width="3.2" fill="none" />
                        <rect x="9" y="27" width="6" height="11" rx="3" fill="#78F000" stroke="#0B0E17" stroke-width="1.4" />
                        <rect x="49" y="27" width="6" height="11" rx="3" fill="#78F000" stroke="#0B0E17" stroke-width="1.4" />
                    </g>
                }.into_any(),
                CosmeticId::Umbrella => view! {
                    <g>
                        <path d="M20 17C20 10.5 25.5 7.5 32 7.5C38.5 7.5 44 10.5 44 17H20Z" fill="#B967FF" stroke="#0B0E17" stroke-width="1.5" />
                        <line x1="32" y1="17" x2="32" y2="23" stroke="#00E5FF" stroke-width="2.2" />
                    </g>
                }.into_any(),
                _ => view! { <g /> }.into_any(),
            }}
        </svg>
    }
}
