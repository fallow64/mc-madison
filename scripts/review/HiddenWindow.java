package review.mixin;

import com.mojang.blaze3d.platform.Window;
import org.lwjgl.sdl.SDLVideo;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.ModifyArg;

// Set the flags before SDL creates the native window, so there is no focus
// change or visible frame at launch. Keep rendering to the normal game target.
@Mixin(Window.class)
abstract class HiddenWindow {
    @ModifyArg(method = "createWindow", index = 3, require = 1,
        at = @At(value = "INVOKE", target =
            "Lcom/mojang/renderpearl/api/device/GpuBackend;createWindow(Ljava/lang/String;IIJ)J"))
    private long background(long flags) {
        return flags | SDLVideo.SDL_WINDOW_HIDDEN | SDLVideo.SDL_WINDOW_NOT_FOCUSABLE;
    }
}
