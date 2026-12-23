# 0.2.1 baseline at 50fdf06

Static audit before implementation. One GUI process and message thread plus one optional WinRT MTA worker for connection profiles, connectivity notifications and media sessions. No application children, helper executables, WMI, service creation or per-exit job. Optional HKCU Run starts a future login session. OS brokers, COM threads, DWM composition, Explorer tray, NCSI connectivity, WLAN AutoConfig, media sessions, Plug and Play, Power and graphics driver counters can incur separate OS costs. No explicit StartService call or requirement for Core Temp to run. No direct network requests.

Required overlay uses User32, GDI layered DIBs, Kernel32, Shell and registry. Optional features use PDH GPU Engine, WDDM adapter data, existing Core Temp mapping, WinRT COM, power scheme queries and device notifications. Imported system DLLs still resolve at launch even for disabled features. No third-party runtime. Dynamic PowerGetEffectiveOverlayScheme is optional. Process exit releases worker and resources by design. Actual service activation, runtime DLL loads, broker CPU, threads and teardown need native tracing.

Mode heartbeat 500 ms or 5 s hidden via tray, RAM every 5 s, logo 42/84 ms or off, bubble 25 ms or hold deadline, power 5 s, metrics 5 s and heat 10 s by default. Owner snapshot about 9.5 MB and 0% CPU/GPU. Prior Wine RSS 22.93 MiB desktop and 23.34 fullscreen, CPU 0.83% and 0.50% of two CPUs. Neither is sustained Windows evidence.

## PE import inventory
- advapi32.dll
- api-ms-win-core-winrt-error-l1-1-0.dll
- api-ms-win-core-winrt-l1-1-0.dll
- gdi32.dll
- kernel32.dll
- ntdll.dll
- ole32.dll
- oleaut32.dll
- pdh.dll
- powrprof.dll
- propsys.dll
- shell32.dll
- user32.dll
- userenv.dll
- ws2_32.dll
- KERNEL32.dll
- msvcrt.dll
- api-ms-win-core-synch-l1-2-0.dll
- bcryptprimitives.dll
