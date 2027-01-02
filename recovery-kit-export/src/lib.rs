use key_gen2::RecoveryKit;

/// [Extension trait] on a [`RecoveryKit`] that adds the ability to export it to various
/// file formats.
///
/// [Extension trait]: https://rust-lang.github.io/rfcs/0445-extension-trait-conventions.html
pub trait RecoveryKitExt {
	fn export_svg(&self, app_name: &str) -> String;
}

impl RecoveryKitExt for RecoveryKit {
	fn export_svg(&self, app_name: &str) -> String {
		todo!()
	}
}
