use crate::*;
use bevy_ahoy::prelude::*;
use bevy_fix_cursor_unlock_web::prelude::*;
use bevy_sprinkles::SprinklesPlugin;
#[cfg(feature = "third_person")]
pub use bevy_third_person_camera::{
    ThirdPersonCamera, ThirdPersonCameraPlugin, ThirdPersonCameraTarget,
};
#[cfg(feature = "top_down")]
pub use bevy_top_down_camera::{TopDownCameraPlugin, TopDownCameraTarget};

pub fn plugin(app: &mut App) {
    app.add_plugins((
        FixPointerUnlockPlugin,
        // The web_audio feature (enabled by our `web` feature) adds the Web Audio backend.
        SeedlingPlugins,
        EnhancedInputPlugin,
        SkeinPlugin::default(),
        PhysicsPlugins::default(),
        SprinklesPlugin,
        AhoyPlugins::default(),
    ));

    #[cfg(feature = "third_person")]
    app.add_plugins(ThirdPersonCameraPlugin).configure_sets(
        PostUpdate,
        bevy_third_person_camera::CameraSyncSet.before(TransformSystems::Propagate),
    );
    #[cfg(feature = "top_down")]
    app.add_plugins(TopDownCameraPlugin).configure_sets(
        PostUpdate,
        bevy_top_down_camera::CameraSyncSet.before(TransformSystems::Propagate),
    );
}
