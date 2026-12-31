#[macro_export]
macro_rules! define_api {
  ($api_trait:ident) => {
    $crate::define_api!($api_trait as $api_trait);
  };
  ($api_trait:ident as $api_name:ident) => {
    paste::paste! {
      #[derive(Clone)]
      pub struct [<$api_name Api>](::std::sync::Arc<dyn $api_trait>);

      reuse impl $api_trait for [<$api_name Api>] { self.0 }

      impl [<$api_name Api>] {
        pub fn new(_impl: ::std::sync::Arc<dyn $api_trait>) -> Self {
          Self(_impl)
        }
      }

      lazy_static::lazy_static! {
        pub static ref [<$api_name:snake:upper _API_KEY>]:
          $crate::utils::context_key::DefaultContextKey<[<$api_name Api>]> =
          $crate::utils::context_key::DefaultContextKey::new(stringify!($api_trait));
      }
    }
  };
}
