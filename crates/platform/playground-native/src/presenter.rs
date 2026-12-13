use super::{NativeGpuResources, NativeHandle};
use std::mem::ManuallyDrop;
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{Direct3D::*, Direct3D12::*, Dxgi::Common::*, Dxgi::*},
    },
    core::Interface,
};

struct CopySlot {
    allocator: ID3D12CommandAllocator,
    commands: ID3D12GraphicsCommandList,
    value: u64,
}

pub struct GpuPresenter {
    queue: ID3D12CommandQueue,
    swapchain: IDXGISwapChain3,
    textures: Vec<ID3D12Resource>,
    ready: ID3D12Fence,
    done: ID3D12Fence,
    slots: Vec<CopySlot>,
    pub generation: u64,
}

impl GpuPresenter {
    pub fn new(hwnd: HWND, resources: NativeGpuResources) -> Result<Self, String> {
        // SAFETY: `create` takes ownership of the handles in `resources`; `hwnd` is the live
        // child window of the NativeSurface and the handles were duplicated into this process
        // by the authenticated peer, which is the contract of GpuPresenter::new.
        unsafe { Self::create(hwnd, resources).map_err(|e| e.to_string()) }
    }
    /// # Safety
    ///
    /// `hwnd` must be a live window created by this process and every handle in `resources`
    /// must be a valid shared NT handle in this process that nothing else closes (ownership is
    /// taken).
    unsafe fn create(hwnd: HWND, resources: NativeGpuResources) -> windows::core::Result<Self> {
        let handles: Vec<_> = resources
            .textures
            .into_iter()
            .chain([resources.ready_fence, resources.done_fence])
            .map(|value| NativeHandle(HANDLE(value as usize as *mut _)))
            .collect();
        // SAFETY: CreateDXGIFactory2 takes only a flags value and returns an owned factory.
        let factory: IDXGIFactory4 = unsafe { CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0))? };
        // SAFETY: the LUID is passed by value; an unknown adapter makes the call return an
        // error instead of undefined behaviour.
        let adapter: IDXGIAdapter = unsafe {
            factory.EnumAdapterByLuid(LUID {
                LowPart: resources.adapter[0],
                HighPart: resources.adapter[1] as i32,
            })?
        };
        let mut device: Option<ID3D12Device> = None;
        // SAFETY: `adapter` is a live DXGI adapter and `&mut device` is a valid out slot for
        // an Option<ID3D12Device>.
        unsafe {
            D3D12CreateDevice(&adapter, D3D_FEATURE_LEVEL_11_0, &mut device)?;
        }
        let device = device.unwrap();
        // SAFETY: `device` is live and the queue description is a stack temporary valid for
        // the call.
        let queue: ID3D12CommandQueue = unsafe {
            device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
                Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
                ..Default::default()
            })?
        };
        let mut textures = Vec::new();
        for handle in &handles[..3] {
            let mut texture: Option<ID3D12Resource> = None;
            // SAFETY: `handle.0` is a valid shared NT handle owned by `handles`, which
            // outlives the call (OpenSharedHandle does not consume it), and `&mut texture` is
            // a valid out slot.
            unsafe {
                device.OpenSharedHandle(handle.0, &mut texture)?;
            }
            textures.push(texture.unwrap());
        }
        let mut ready = None;
        let mut done = None;
        // SAFETY: `handles[3]` and `handles[4]` are the valid shared fence handles owned by
        // `handles` (five were collected above), and `ready`/`done` are valid out slots.
        unsafe {
            device.OpenSharedHandle(handles[3].0, &mut ready)?;
            device.OpenSharedHandle(handles[4].0, &mut done)?;
        }
        // SAFETY: `queue` is the DIRECT command queue the flip-model swap chain needs, `hwnd`
        // is a live window (caller contract), the description is a stack temporary, and the
        // optional full-screen and output parameters are None.
        let swapchain: IDXGISwapChain3 = unsafe {
            factory
                .CreateSwapChainForHwnd(
                    &queue,
                    hwnd,
                    &DXGI_SWAP_CHAIN_DESC1 {
                        Width: resources.size[0],
                        Height: resources.size[1],
                        Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                        SampleDesc: DXGI_SAMPLE_DESC {
                            Count: 1,
                            Quality: 0,
                        },
                        BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                        BufferCount: 3,
                        Scaling: DXGI_SCALING_STRETCH,
                        SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                        AlphaMode: DXGI_ALPHA_MODE_IGNORE,
                        ..Default::default()
                    },
                    None,
                    None,
                )?
                .cast()?
        };
        let mut slots = Vec::new();
        for _ in 0..3 {
            // SAFETY: `device` is live; CreateCommandAllocator takes a plain list type and
            // returns an owned interface.
            let allocator =
                unsafe { device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)? };
            // SAFETY: `allocator` was created above on the same device with the same DIRECT
            // type; no initial pipeline state (None) is valid.
            let commands: ID3D12GraphicsCommandList = unsafe {
                device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None)?
            };
            // SAFETY: `commands` was just created in the recording state and nothing else has
            // recorded into it, so closing it exactly once is valid.
            unsafe {
                commands.Close()?;
            }
            slots.push(CopySlot {
                allocator,
                commands,
                value: 0,
            });
        }
        Ok(Self {
            queue,
            swapchain,
            textures,
            ready: ready.unwrap(),
            done: done.unwrap(),
            slots,
            generation: resources.generation,
        })
    }

    pub fn present(&mut self, slot: usize, value: u64) -> Result<(), String> {
        // SAFETY: `present_inner` only requires `&mut self`; the slot index is bounds-checked
        // inside before it is used.
        unsafe { self.present_inner(slot, value).map_err(|e| e.to_string()) }
    }
    /// # Safety
    ///
    /// `self` must own live swap-chain and fence objects (guaranteed by construction in
    /// `create`); the call must happen on the thread that owns the presenter.
    unsafe fn present_inner(&mut self, slot: usize, value: u64) -> windows::core::Result<()> {
        if slot >= self.textures.len() {
            return Err(windows::core::Error::empty());
        }
        // SAFETY: `self.swapchain` is a live swap chain owned by `self`; the call is a read-
        // only query.
        let index = unsafe { self.swapchain.GetCurrentBackBufferIndex() } as usize;
        let copy = &mut self.slots[index];
        // Only allocator retirement can wait. Producer/consumer texture readiness
        // is synchronized by GPU queues, never by a JavaScript acknowledgment.
        // SAFETY: `self.done` is a live fence owned by `self`; GetCompletedValue is a read-
        // only query.
        while unsafe { self.done.GetCompletedValue() } < copy.value {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        // SAFETY: `index` was just returned by the swap chain, so it is a valid buffer index,
        // and `self.swapchain` is alive.
        let backbuffer: ID3D12Resource = unsafe { self.swapchain.GetBuffer(index as u32)? };
        // SAFETY: the loop above waited until `done` reached `copy.value`, so this slot's
        // allocator and list are no longer in use by the GPU and may be Reset.
        // `self.textures[slot]` is bounds-checked at the top and is in COMMON after the
        // producer's copy; `backbuffer` is in PRESENT as flip-model buffers are, and every
        // barrier returns both resources to those states. `self.ready`/`self.done` are fences
        // opened from shared handles on the same device, and the list is closed before
        // ExecuteCommandLists. The calls happen on the thread holding `&mut self`.
        unsafe {
            copy.allocator.Reset()?;
            copy.commands.Reset(&copy.allocator, None)?;
            barrier(
                &copy.commands,
                &self.textures[slot],
                D3D12_RESOURCE_STATE_COMMON,
                D3D12_RESOURCE_STATE_COPY_SOURCE,
            );
            barrier(
                &copy.commands,
                &backbuffer,
                D3D12_RESOURCE_STATE_PRESENT,
                D3D12_RESOURCE_STATE_COPY_DEST,
            );
            copy.commands
                .CopyResource(&backbuffer, &self.textures[slot]);
            barrier(
                &copy.commands,
                &self.textures[slot],
                D3D12_RESOURCE_STATE_COPY_SOURCE,
                D3D12_RESOURCE_STATE_COMMON,
            );
            barrier(
                &copy.commands,
                &backbuffer,
                D3D12_RESOURCE_STATE_COPY_DEST,
                D3D12_RESOURCE_STATE_PRESENT,
            );
            copy.commands.Close()?;
            self.queue.Wait(&self.ready, value)?;
            self.queue
                .ExecuteCommandLists(&[Some(copy.commands.cast()?)]);
            let presented = self.swapchain.Present(0, DXGI_PRESENT(0));
            self.queue.Signal(&self.done, value)?;
            copy.value = value;
            presented.ok()?;
        }
        Ok(())
    }
}
impl Drop for GpuPresenter {
    fn drop(&mut self) {
        let maximum = self.slots.iter().map(|slot| slot.value).max().unwrap_or(0);
        // SAFETY: `self.done` is a live fence owned by `self`; GetCompletedValue is a read-
        // only query.
        while unsafe { self.done.GetCompletedValue() } < maximum {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }
}

/// # Safety
///
/// `list` must be in the recording state and `resource` must be a live resource of the same
/// device as `list`.
unsafe fn barrier(
    list: &ID3D12GraphicsCommandList,
    resource: &ID3D12Resource,
    before: D3D12_RESOURCE_STATES,
    after: D3D12_RESOURCE_STATES,
) {
    let mut barrier = D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            Transition: ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                pResource: ManuallyDrop::new(Some(resource.clone())),
                Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                StateBefore: before,
                StateAfter: after,
            }),
        },
    };
    // SAFETY: `list` is in the recording state (caller contract) and `resource` is live.
    // ResourceBarrier copies the array during the call; the reference taken by
    // `resource.clone()` in the ManuallyDrop field is released exactly once by
    // `ManuallyDrop::drop`, and `Anonymous.Transition` is the union field initialised above.
    unsafe {
        list.ResourceBarrier(&[barrier.clone()]);
        ManuallyDrop::drop(&mut (*barrier.Anonymous.Transition).pResource);
    }
}
