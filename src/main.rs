mod commands;
mod converters;
mod ccl_list_parser;

use commands::from_ccl::FromCcl;
use commands::to_ccl::ToCcl;
use nu_plugin::{serve_plugin, JsonSerializer, Plugin, PluginCommand};

pub struct CclPlugin;

impl Plugin for CclPlugin {
    fn version(&self) -> String {
        env!("CARGO_PKG_VERSION").into()
    }

    fn commands(&self) -> Vec<Box<dyn PluginCommand<Plugin = Self>>> {
        vec![Box::new(FromCcl), Box::new(ToCcl)]
    }
}

fn main() {
    serve_plugin(&CclPlugin, JsonSerializer);
}
