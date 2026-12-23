package review.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import review.MoveCamera;

// Apply the exact eye after entity interpolation, before projection and culling.
@Mixin(net.minecraft.client.Camera.class)
abstract class Lens {
    @Shadow protected abstract void setPosition(double x, double y, double z);
    @Shadow protected abstract void setRotation(float yaw, float pitch);

    @Inject(method = "alignWithEntity", at = @At("RETURN"), require = 1)
    private void filmLens(float partial, CallbackInfo info) {
        var pose = MoveCamera.pose();
        if (pose == null) return;
        setRotation(pose.yaw(), pose.pitch());
        setPosition(pose.x(), pose.y(), pose.z());
    }
}
