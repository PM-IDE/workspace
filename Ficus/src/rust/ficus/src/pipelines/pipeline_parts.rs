use crate::{
  pipelines::{
    context::{PipelineContext, PipelineInfrastructure},
    errors::pipeline_errors::{MissingContextError, PipelinePartExecutionError, RawPartExecutionError},
    pipelines::{DefaultPipelinePart, PipelinePartFactory},
  },
  utils::{
    context_key::DefaultContextKey,
    performance::performance_cookie::performance_cookie,
    user_data::{
      keys::Key,
      user_data::{UserData, UserDataImpl},
    },
  },
};
use derive_new::new;
use fancy_regex::Regex;
use std::{cell::LazyCell, collections::HashMap};

pub struct PipelineParts {
  names_to_parts: HashMap<String, PipelinePartFactory>,
}

#[derive(new)]
pub struct PipelinePartDescriptor {
  name: String,
}

impl PipelinePartDescriptor {
  pub fn name(self) -> String {
    self.name
  }
}

impl PipelineParts {
  pub fn find_part(&self, name: &str) -> Option<&PipelinePartFactory> {
    self.names_to_parts.get(name)
  }
}

unsafe impl Sync for PipelineParts {}
unsafe impl Send for PipelineParts {}

#[macro_export]
macro_rules! pipeline_part {
  ($name:ident, $body:expr) => {
    paste::item! {
      pub(super) fn $name () -> (String, PipelinePartFactory) {
        Self::create_pipeline_part(Self::[<$name:upper>], &|context, infra, config| {
          $body(context, infra, config)
        })
      }
    }
  };
}

pub const PIPELINE_PARTS: LazyCell<PipelineParts> = LazyCell::new(|| PipelineParts::new());

impl PipelineParts {
  fn new() -> Self {
    let parts = vec![
      Self::read_log_from_xes(),
      Self::write_log_to_xes(),
      Self::find_primitive_tandem_arrays(),
      Self::find_maximal_tandem_arrays(),
      Self::find_maximal_repeats(),
      Self::find_super_maximal_repeats(),
      Self::find_near_super_maximal_repeats(),
      Self::discover_activities(),
      Self::discover_activities_instances(),
      Self::create_log_from_activities(),
      Self::filter_events_by_name(),
      Self::filter_events_by_regex(),
      Self::remain_events_by_regex(),
      Self::filter_log_by_variants(),
      Self::draw_placement_of_event_by_name(),
      Self::draw_placement_of_event_by_regex(),
      Self::draw_full_activities_diagram(),
      Self::draw_short_activities_diagram(),
      Self::get_event_log_info(),
      Self::clear_activities(),
      Self::get_underlying_events_count(),
      Self::filter_traces_by_events_count(),
      Self::traces_diversity_diagram(),
      Self::get_names_event_log(),
      Self::get_hashes_event_log(),
      Self::use_names_event_log(),
      Self::discover_activities_for_several_levels(),
      Self::discover_activities_in_unattached_subtraces(),
      Self::discover_activities_until_no_more(),
      Self::execute_with_each_activity_log(),
      Self::substitute_underlying_events(),
      Self::execute_frontend_pipeline(),
      Self::apply_class_extractor(),
      Self::discover_petri_net_alpha(),
      Self::serialize_petri_net(),
      Self::add_artificial_start_end_events(),
      Self::add_artificial_start_events(),
      Self::add_artificial_end_events(),
      Self::discover_petri_net_alpha_plus(),
      Self::discover_petri_net_alpha_plus_plus(),
      Self::discover_petri_net_alpha_plus_plus_nfc(),
      Self::discover_dfg(),
      Self::discover_petri_net_heuristic(),
      Self::discover_fuzzy_graph(),
      Self::annotate_petri_net_count(),
      Self::annotate_petri_net_frequency(),
      Self::annotate_petri_net_trace_frequency(),
      Self::ensure_initial_marking(),
      Self::read_log_from_bxes(),
      Self::clusterize_activities_from_traces_kmeans(),
      Self::clusterize_activities_from_traces_kmeans_grid_search(),
      Self::clusterize_activities_from_traces_dbscan(),
      Self::create_traces_activities_dataset(),
      Self::write_log_to_bxes(),
      Self::clusterize_log_traces(),
      Self::serialize_activities_logs(),
      Self::read_xes_log_from_bytes(),
      Self::read_bxes_log_from_bytes(),
      Self::write_bxes_log_to_bytes(),
      Self::write_xes_log_to_bytes(),
      Self::reverse_hierarchy_indices(),
      Self::discover_cases(),
      Self::annotate_graph_with_time(),
      Self::traces_diversity_diagram_by_attribute(),
      Self::discover_dfg_by_attribute(),
      Self::append_attributes_to_name(),
      Self::merge_xes_logs_from_paths(),
      Self::discover_dfg_stream(),
      Self::discover_petri_net_alpha_stream(),
      Self::discover_log_timeline_diagram(),
      Self::create_threads_log(),
      Self::abstract_timeline_diagram(),
      Self::clusterize_log_traces_k_means_grid_search(),
      Self::clusterize_log_traces_dbscan_grid_search(),
      Self::discover_ecfg(),
      Self::summarize_ecfg(),
      Self::summarize_event_log(),
      Self::discover_loops_strict(),
      Self::discover_traces_timeline_diagram(),
      Self::prepare_software_event_log(),
      Self::shorten_allocation_type(),
      Self::shorten_method_names(),
      Self::set_methods_display_name(),
      Self::remain_only_method_start_events(),
      Self::remain_only_method_end_events(),
      Self::discover_multithreaded_dfg(),
      Self::abstract_multithreaded_events_groups(),
      Self::merge_graphs(),
      Self::add_graph_to_graphs(),
      Self::clear_graphs(),
      Self::terminate_if_empty_log(),
      Self::create_ocel_annotation_for_dag(),
      Self::convert_ecfg_to_petri_net(),
      Self::serialize_petri_net_bytes(),
      Self::serialize_graph_prom(),
      Self::serialize_graph_prom_bytes(),
      Self::get_graph_info(),
      Self::get_petri_net_info(),
      Self::dump_activities_logs_json(),
    ];

    let mut names_to_parts = HashMap::new();
    for part in parts {
      let prev = names_to_parts.insert(part.0.to_owned(), part.1);
      assert!(prev.is_none());
    }

    Self { names_to_parts }
  }

  pub fn len(&self) -> usize {
    self.names_to_parts.len()
  }

  pub fn pipeline_parts_descriptors(&self) -> Vec<PipelinePartDescriptor> {
    let mut descriptors = vec![];
    for factory in self.names_to_parts.values() {
      let name = factory(Box::default()).name().to_owned();
      descriptors.push(PipelinePartDescriptor::new(name))
    }

    descriptors
  }

  pub(super) fn create_pipeline_part(
    name: &'static str,
    executor: &'static impl Fn(&mut PipelineContext, &PipelineInfrastructure, &UserDataImpl) -> Result<(), PipelinePartExecutionError>,
  ) -> (String, PipelinePartFactory) {
    (
      name.to_string(),
      Box::new(|config| {
        DefaultPipelinePart::new(
          name.to_string(),
          config,
          Box::new(|context, infra, config| performance_cookie(name, infra, &mut || executor(context, infra, config))),
        )
      }),
    )
  }

  pub(super) fn get_user_data<'a, T>(context: &'a impl UserData, key: &DefaultContextKey<T>) -> Result<&'a T, PipelinePartExecutionError> {
    match context.concrete(key.key()) {
      Some(value) => Ok(value),
      None => Err(PipelinePartExecutionError::MissingContext(MissingContextError::new(
        key.key().name().to_owned(),
      ))),
    }
  }

  pub(super) fn get_user_data_mut<'a, T>(
    context: &'a PipelineContext,
    key: &DefaultContextKey<T>,
  ) -> Result<&'a mut T, PipelinePartExecutionError> {
    match context.concrete_mut(key.key()) {
      Some(value) => Ok(value),
      None => Err(PipelinePartExecutionError::MissingContext(MissingContextError::new(
        key.key().name().to_owned(),
      ))),
    }
  }

  pub(super) fn try_parse_regex(raw_regex: &str) -> Result<Regex, PipelinePartExecutionError> {
    match Regex::new(raw_regex) {
      Ok(regex) => Ok(regex),
      Err(err) => Err(PipelinePartExecutionError::Raw(RawPartExecutionError::new(err.to_string()))),
    }
  }
}
