use crate::{
  event_log::{
    core::{event::event::Event, event_log::EventLog, trace::trace::Trace},
    xes::xes_event::XesEventImpl,
  },
  features::{
    analysis::{
      directly_follows_graph::{construct_dfg, construct_dfg_by_attribute},
      log_info::{event_log_info::OfflineEventLogInfo, log_info_creation_dto::EventLogInfoCreationDto},
    },
    discovery::{
      alpha::{
        alpha::{discover_petri_net_alpha, discover_petri_net_alpha_plus, find_transitions_one_length_loop},
        alpha_plus_plus_nfc::alpha_plus_plus_nfc::discover_petri_net_alpha_plus_plus_nfc,
        providers::{alpha_plus_provider::AlphaPlusRelationsProviderImpl, alpha_provider::DefaultAlphaRelationsProvider},
      },
      ecfg::{
        context_keys::{NODE_INNER_GRAPH_KEY, NODE_UNDERLYING_PATTERNS_INFOS_KEY},
        discovery_xes::discover_ecfg_from_event_log,
        to_petri_net::convert_ecfg_to_petri_net,
      },
      fuzzy::fuzzy_miner::discover_graph_fuzzy,
      heuristic::heuristic_miner::discover_petri_net_heuristic,
      petri_net::{
        marking::ensure_initial_marking,
        pnml_serialization::{serialize_to_pnml, serialize_to_pnml_file},
      },
      relations::triangle_relation::OfflineTriangleRelation,
    },
  },
  pipeline_part,
  pipelines::{
    apis::logs_summarizer::{LOGS_SUMMARIZER_API_KEY, LogsSummarizerApi, LogsSummarizerImpl, SummarizationRequest},
    context::{PipelineContext, PipelineInfrastructure},
    errors::pipeline_errors::{PipelinePartExecutionError, RawPartExecutionError},
    keys::context_keys::{
      AND_THRESHOLD_KEY, ATTRIBUTE_KEY, BINARY_FREQUENCY_SIGNIFICANCE_THRESHOLD_KEY, BYTES_KEY, DEPENDENCY_THRESHOLD_KEY,
      EDGE_CUTOFF_THRESHOLD_KEY, EVENT_LOG_INFO_KEY, EVENT_LOG_KEY, GRAPH_KEY, LOOP_LENGTH_TWO_THRESHOLD_KEY,
      MERGE_SEQUENCES_OF_EVENTS_KEY, NODE_CUTOFF_THRESHOLD_KEY, PATH_KEY, PETRI_NET_KEY, PNML_USE_NAMES_AS_IDS_KEY,
      POSITIVE_OBSERVATIONS_THRESHOLD_KEY, PRESERVE_THRESHOLD_KEY, RATIO_THRESHOLD_KEY, RELATIVE_TO_BEST_THRESHOLD_KEY,
      ROOT_SEQUENCE_KIND_KEY, SOLUTION_ID_KEY, SUMMARIZATION_KEY, THREAD_ATTRIBUTE_KEY, UNARY_FREQUENCY_THRESHOLD_KEY, UTILITY_RATE_KEY,
    },
    pipeline_parts::PipelineParts,
    pipelines::PipelinePartFactory,
  },
  utils::{
    graph::graph::DefaultGraph,
    user_data::user_data::{UserData, UserDataImpl},
  },
};
use std::{collections::HashMap, sync::Arc};

impl PipelineParts {
  pipeline_part!(discover_petri_net_alpha, |context: &mut PipelineContext, _, _| {
    let log = Self::get_user_data(context, &EVENT_LOG_KEY)?;
    let event_log_info = OfflineEventLogInfo::create_from(EventLogInfoCreationDto::default(log));
    let provider = DefaultAlphaRelationsProvider::new(&event_log_info);
    let discovered_net = discover_petri_net_alpha(&provider);

    context.put_concrete(PETRI_NET_KEY.key(), discovered_net);

    Ok(())
  });

  pipeline_part!(discover_petri_net_alpha_stream, |context: &mut PipelineContext, _, _| {
    let event_log_info = Self::get_user_data(context, &EVENT_LOG_INFO_KEY)?;
    let provider = DefaultAlphaRelationsProvider::new(event_log_info);
    let discovered_net = discover_petri_net_alpha(&provider);

    context.put_concrete(PETRI_NET_KEY.key(), discovered_net);

    Ok(())
  });

  pipeline_part!(serialize_petri_net, |context: &mut PipelineContext, _, config: &UserDataImpl| {
    let petri_net = Self::get_user_data(context, &PETRI_NET_KEY)?;
    let save_path = Self::get_user_data(config, &PATH_KEY)?;
    let use_names_as_ids = *Self::get_user_data(config, &PNML_USE_NAMES_AS_IDS_KEY)?;

    match serialize_to_pnml_file(petri_net, save_path, use_names_as_ids) {
      Ok(_) => Ok(()),
      Err(error) => Err(PipelinePartExecutionError::Raw(RawPartExecutionError::new(error.to_string()))),
    }
  });

  pipeline_part!(
    serialize_petri_net_bytes,
    |context: &mut PipelineContext, _, config: &UserDataImpl| {
      let petri_net = Self::get_user_data(context, &PETRI_NET_KEY)?;
      let use_names_as_ids = *Self::get_user_data(config, &PNML_USE_NAMES_AS_IDS_KEY)?;

      match serialize_to_pnml(petri_net, use_names_as_ids) {
        Ok(content) => {
          context.put_concrete::<Vec<u8>>(BYTES_KEY.key(), content.as_bytes().to_vec());
          Ok(())
        }
        Err(err) => Err(PipelinePartExecutionError::Raw(RawPartExecutionError::new(err.to_string()))),
      }
    }
  );

  pipeline_part!(discover_petri_net_alpha_plus, |context: &mut PipelineContext, _, _| {
    Self::do_discover_petri_net_alpha_plus(context, false)
  });

  fn do_discover_petri_net_alpha_plus(context: &mut PipelineContext, alpha_plus_plus: bool) -> Result<(), PipelinePartExecutionError> {
    let log = Self::get_user_data(context, &EVENT_LOG_KEY)?;

    let one_length_loop_transitions = find_transitions_one_length_loop(log);
    let original_log_info = OfflineEventLogInfo::create_from(EventLogInfoCreationDto::default(log));

    let dto = EventLogInfoCreationDto::default_ignore(log, &one_length_loop_transitions);
    let ignored_event_log_info = OfflineEventLogInfo::create_from(dto);

    let triangle_relation = OfflineTriangleRelation::new(log);

    let provider = AlphaPlusRelationsProviderImpl::new(&ignored_event_log_info, &triangle_relation, &one_length_loop_transitions);

    let discovered_net = discover_petri_net_alpha_plus(&provider, &original_log_info, alpha_plus_plus);

    context.put_concrete(PETRI_NET_KEY.key(), discovered_net);

    Ok(())
  }

  pipeline_part!(discover_petri_net_alpha_plus_plus, |context: &mut PipelineContext, _, _| {
    Self::do_discover_petri_net_alpha_plus(context, true)
  });

  pipeline_part!(discover_petri_net_alpha_plus_plus_nfc, |context: &mut PipelineContext, _, _| {
    let log = Self::get_user_data(context, &EVENT_LOG_KEY)?;
    let discovered_petri_net = discover_petri_net_alpha_plus_plus_nfc(log);
    context.put_concrete(PETRI_NET_KEY.key(), discovered_petri_net);

    Ok(())
  });

  pipeline_part!(discover_dfg, |context: &mut PipelineContext, _, config: &UserDataImpl| {
    let log = Self::get_user_data(context, &EVENT_LOG_KEY)?;
    let creation_dto = match Self::get_user_data(config, &THREAD_ATTRIBUTE_KEY) {
      Ok(thread_attribute) => EventLogInfoCreationDto::default_thread(log, thread_attribute.clone()),
      Err(_) => EventLogInfoCreationDto::default(log),
    };

    context.put_concrete(GRAPH_KEY.key(), construct_dfg(&OfflineEventLogInfo::create_from(creation_dto)));

    Ok(())
  });

  pipeline_part!(discover_dfg_stream, |context: &mut PipelineContext, _, _| {
    let info = Self::get_user_data(context, &EVENT_LOG_INFO_KEY)?;
    context.put_concrete(GRAPH_KEY.key(), construct_dfg(info));

    Ok(())
  });

  pipeline_part!(
    discover_dfg_by_attribute,
    |context: &mut PipelineContext, _, config: &UserDataImpl| {
      let log = Self::get_user_data(context, &EVENT_LOG_KEY)?;
      let attribute = Self::get_user_data(config, &ATTRIBUTE_KEY)?;
      let dfg = construct_dfg_by_attribute(log, attribute);

      context.put_concrete(GRAPH_KEY.key(), dfg);

      Ok(())
    }
  );

  pipeline_part!(
    discover_petri_net_heuristic,
    |context: &mut PipelineContext, _, config: &UserDataImpl| {
      let log = Self::get_user_data(context, &EVENT_LOG_KEY)?;
      let dependency_threshold = *Self::get_user_data(config, &DEPENDENCY_THRESHOLD_KEY)?;
      let positive_observations_threshold = *Self::get_user_data(config, &POSITIVE_OBSERVATIONS_THRESHOLD_KEY)? as usize;
      let relative_to_best_threshold = *Self::get_user_data(config, &RELATIVE_TO_BEST_THRESHOLD_KEY)?;
      let and_threshold = *Self::get_user_data(config, &AND_THRESHOLD_KEY)?;
      let loop_length_two_threshold = *Self::get_user_data(config, &LOOP_LENGTH_TWO_THRESHOLD_KEY)?;

      let triangle_relation = OfflineTriangleRelation::new(log);
      let info = OfflineEventLogInfo::create_from(EventLogInfoCreationDto::default(log));

      let petri_net = discover_petri_net_heuristic(
        &info,
        &triangle_relation,
        dependency_threshold,
        positive_observations_threshold,
        relative_to_best_threshold,
        and_threshold,
        loop_length_two_threshold,
      );

      context.put_concrete(PETRI_NET_KEY.key(), petri_net);

      Ok(())
    }
  );

  pipeline_part!(discover_fuzzy_graph, |context: &mut PipelineContext, _, config: &UserDataImpl| {
    let log = Self::get_user_data(context, &EVENT_LOG_KEY)?;
    let unary_freq_threshold = *Self::get_user_data(config, &UNARY_FREQUENCY_THRESHOLD_KEY)?;
    let binary_sig_threshold = *Self::get_user_data(config, &BINARY_FREQUENCY_SIGNIFICANCE_THRESHOLD_KEY)?;
    let preserve_ratio = *Self::get_user_data(config, &PRESERVE_THRESHOLD_KEY)?;
    let ratio_threshold = *Self::get_user_data(config, &RATIO_THRESHOLD_KEY)?;
    let utility_rate = *Self::get_user_data(config, &UTILITY_RATE_KEY)?;
    let edge_cutoff_threshold = *Self::get_user_data(config, &EDGE_CUTOFF_THRESHOLD_KEY)?;
    let node_cutoff_threshold = *Self::get_user_data(config, &NODE_CUTOFF_THRESHOLD_KEY)?;

    let graph = discover_graph_fuzzy(
      log,
      unary_freq_threshold,
      binary_sig_threshold,
      preserve_ratio,
      ratio_threshold,
      utility_rate,
      edge_cutoff_threshold,
      node_cutoff_threshold,
    );

    context.put_concrete(GRAPH_KEY.key(), graph.to_default_graph());

    Ok(())
  });

  pipeline_part!(ensure_initial_marking, |context: &mut PipelineContext, _, _| {
    let petri_net = Self::get_user_data_mut(context, &PETRI_NET_KEY)?;
    let log = Self::get_user_data(context, &EVENT_LOG_KEY)?;
    ensure_initial_marking(log, petri_net);

    Ok(())
  });

  pipeline_part!(discover_ecfg, |context: &mut PipelineContext, _, config: &UserDataImpl| {
    let log = Self::get_user_data_mut(context, &EVENT_LOG_KEY)?;
    let root_sequence_kind = Self::get_user_data(config, &ROOT_SEQUENCE_KIND_KEY)?;
    let merge_sequences_of_events = Self::get_user_data(config, &MERGE_SEQUENCES_OF_EVENTS_KEY)?;

    match discover_ecfg_from_event_log(log, *root_sequence_kind, *merge_sequences_of_events) {
      Ok(graph) => {
        context.put_concrete(GRAPH_KEY.key(), graph);
        Ok(())
      }
      Err(err) => Err(PipelinePartExecutionError::Raw(RawPartExecutionError::new(err.to_string()))),
    }
  });

  pipeline_part!(summarize_event_log, |context: &mut PipelineContext,
                                       infra: &PipelineInfrastructure,
                                       config: &UserDataImpl| {
    let event_log = Self::get_user_data(context, &EVENT_LOG_KEY)?;
    let solution_id = *Self::get_user_data(config, &SOLUTION_ID_KEY)?;

    let summarizer = infra
      .get_api(&LOGS_SUMMARIZER_API_KEY)
      .map_err(|error| -> PipelinePartExecutionError { error.into() })?;

    let traces = event_log
      .traces()
      .iter()
      .filter_map(|trace| {
        let trace = trace.borrow();
        (!trace.events().is_empty()).then(|| {
          trace
            .events()
            .iter()
            .map(|event| Self::event_to_summarization_attributes(&event.borrow()))
            .collect::<Vec<_>>()
        })
      })
      .collect::<Vec<_>>();

    if traces.is_empty() {
      return Err(PipelinePartExecutionError::new_raw(
        "Event log contains no non-empty traces to summarize",
      ));
    }

    let summary = summarizer
      .summarize(&SummarizationRequest::new(solution_id as usize, traces))
      .map_err(|error| PipelinePartExecutionError::new_raw(error.to_string()))?;

    context.put_concrete(SUMMARIZATION_KEY.key(), Arc::<str>::from(summary));

    Ok(())
  });

  fn event_to_summarization_attributes(event: &XesEventImpl) -> HashMap<Arc<str>, Arc<str>> {
    let mut attributes = event
      .ordered_payload()
      .into_iter()
      .map(|(key, value)| (Arc::clone(key), value.to_string_repr()))
      .collect::<HashMap<_, _>>();

    attributes.insert(Arc::from("name"), Arc::clone(event.name_pointer()));
    attributes.insert(Arc::from("time"), Arc::from(event.timestamp().to_rfc3339()));

    attributes
  }

  fn summarize_ecfg_nodes(
    graph: &mut DefaultGraph,
    summarizer: &LogsSummarizerApi,
    solution_id: usize,
  ) -> Result<(), PipelinePartExecutionError> {
    for node in graph.all_nodes_mut() {
      if let Some(inner_graph) = node.user_data_mut().concrete_mut(NODE_INNER_GRAPH_KEY.key()) {
        Self::summarize_ecfg_nodes(inner_graph, summarizer, solution_id)?;
      }

      if let Some(patterns) = node.user_data().concrete(NODE_UNDERLYING_PATTERNS_INFOS_KEY.key()) {
        let traces = patterns
          .iter()
          .filter_map(|pattern| match pattern.value().underlying_sequence().as_slice() {
            [] => None,
            events => Some(
              events
                .iter()
                .map(|event| Self::event_to_summarization_attributes(&*event.borrow()))
                .collect(),
            ),
          })
          .collect::<Vec<_>>();

        if !traces.is_empty() {
          let summary = summarizer
            .summarize(&SummarizationRequest::new(solution_id, traces))
            .map_err(|error| PipelinePartExecutionError::new_raw(error.to_string()))?;

          node
            .user_data_mut()
            .put_concrete(SUMMARIZATION_KEY.key(), Arc::<str>::from(summary));
        }
      }
    }

    Ok(())
  }

  pipeline_part!(summarize_ecfg, |ctxt: &mut PipelineContext,
                                  infra: &PipelineInfrastructure,
                                  config: &UserDataImpl| {
    let graph = Self::get_user_data_mut(ctxt, &GRAPH_KEY)?;
    let solution_id = *Self::get_user_data(config, &SOLUTION_ID_KEY)?;

    let api = infra
      .get_api(&LOGS_SUMMARIZER_API_KEY)
      .map_err(|error| -> PipelinePartExecutionError { error.into() })?;

    Self::summarize_ecfg_nodes(graph, api, solution_id as usize)?;

    Ok(())
  });

  pipeline_part!(convert_ecfg_to_petri_net, |context: &mut PipelineContext, _, _| {
    let graph = Self::get_user_data(context, &GRAPH_KEY)?;
    let petri_net = convert_ecfg_to_petri_net(graph);
    let petri_net = petri_net.map_err(|err| PipelinePartExecutionError::new_raw(err.to_string()))?;

    context.put_concrete(PETRI_NET_KEY.key(), petri_net);
    Ok(())
  });
}
