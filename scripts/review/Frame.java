package review.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import review.MoveCamera;

@Mixin(net.minecraft.client.renderer.GameRenderer.class)
abstract class Frame {
    @Inject(method = "render()V", at = @At("RETURN"), require = 1)
    private void filmFrame(CallbackInfo info) {
        MoveCamera.rendered();
    }
}
