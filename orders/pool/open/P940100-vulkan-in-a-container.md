---
id: "P940100"
agent: any
created: "2026-12-25T14:16:42Z"
type: research
kind_of_delivery: doc
priority: P1
target: "wiki"
release: "v0.0.48"
commit: "7be588c9f50d19ed9362ecd652011e9615f1f04b"
depends_on: []
status: open
---

# P940100 · vulkan in a container

ROLE: careful reader of primary sources.
OBJECTIVE: answer one question with facts that anybody can check.
QUESTION: Vulkan on a screen, inside a Linux container that has an NVIDIA card but only its EGL and CUDA libraries: how do people get VK_KHR_surface / VK_KHR_xlib_surface, or VK_EXT_headless_surface, with a virtual X server?
ANSWER WANTED: a method that somebody ran, with driver version, the packages or files that are missing, and the exact check that shows it works. Say if it is impossible without the host.
LOOK FIRST IN: NVIDIA container toolkit docs and issues, Khronos loader issues, Godot and Unreal issues on headless rendering.
MANDATORY CONTENT: for each fact a link and the date of the source; write "not found" where it is not found. No guesses.
RULES: no row without a page that you opened. Never fill a gap from memory or from a search summary. A secondary source is labelled as such.
STOP: when the content is complete, or deliver a file whose first line is "NOT DONE:" and the cause. "Not found" and NOT DONE are good deliveries.
WHEN: by tomorrow noon (26 December). A good half early is worth more than everything late.
OUTPUT: one new file inbox/geminitask/<YYYY-MM-DD>-vulkan-in-a-container.md that starts with exactly this front matter, with agent, model, env and run filled in:

---
kind: doc
agent: geminitask
model: <public model name>
role: curator
env: <broad environment, for example container-x86_64>
run: <opaque run id>
key: vulkan-in-a-container
target: wiki
order: P940100
---
