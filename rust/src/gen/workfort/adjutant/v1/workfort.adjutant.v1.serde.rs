// @generated
impl serde::Serialize for AgentStateChanged {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.meta.is_some() {
            len += 1;
        }
        if !self.agent_id.is_empty() {
            len += 1;
        }
        if !self.agent_name.is_empty() {
            len += 1;
        }
        if !self.runtime.is_empty() {
            len += 1;
        }
        if !self.previous_state.is_empty() {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if self.since.is_some() {
            len += 1;
        }
        if self.occurred_at.is_some() {
            len += 1;
        }
        if self.ready {
            len += 1;
        }
        if self.healthy {
            len += 1;
        }
        if !self.unhealthy_reason.is_empty() {
            len += 1;
        }
        if self.unhealthy_since.is_some() {
            len += 1;
        }
        if !self.unhealthy_detail.is_empty() {
            len += 1;
        }
        if self.profile_revision != 0 {
            len += 1;
        }
        if self.awaiting_sign_in {
            len += 1;
        }
        if !self.boot_error.is_empty() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        if !self.adjutant_version.is_empty() {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.AgentStateChanged", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.agent_name.is_empty() {
            struct_ser.serialize_field("agent_name", &self.agent_name)?;
        }
        if !self.runtime.is_empty() {
            struct_ser.serialize_field("runtime", &self.runtime)?;
        }
        if !self.previous_state.is_empty() {
            struct_ser.serialize_field("previous_state", &self.previous_state)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if let Some(v) = self.since.as_ref() {
            struct_ser.serialize_field("since", v)?;
        }
        if let Some(v) = self.occurred_at.as_ref() {
            struct_ser.serialize_field("occurred_at", v)?;
        }
        if self.ready {
            struct_ser.serialize_field("ready", &self.ready)?;
        }
        if self.healthy {
            struct_ser.serialize_field("healthy", &self.healthy)?;
        }
        if !self.unhealthy_reason.is_empty() {
            struct_ser.serialize_field("unhealthy_reason", &self.unhealthy_reason)?;
        }
        if let Some(v) = self.unhealthy_since.as_ref() {
            struct_ser.serialize_field("unhealthy_since", v)?;
        }
        if !self.unhealthy_detail.is_empty() {
            struct_ser.serialize_field("unhealthy_detail", &self.unhealthy_detail)?;
        }
        if self.profile_revision != 0 {
            struct_ser.serialize_field("profile_revision", &self.profile_revision)?;
        }
        if self.awaiting_sign_in {
            struct_ser.serialize_field("awaiting_sign_in", &self.awaiting_sign_in)?;
        }
        if !self.boot_error.is_empty() {
            struct_ser.serialize_field("boot_error", &self.boot_error)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        if !self.adjutant_version.is_empty() {
            struct_ser.serialize_field("adjutant_version", &self.adjutant_version)?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AgentStateChanged {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "agent_id",
            "agentId",
            "agent_name",
            "agentName",
            "runtime",
            "previous_state",
            "previousState",
            "state",
            "since",
            "occurred_at",
            "occurredAt",
            "ready",
            "healthy",
            "unhealthy_reason",
            "unhealthyReason",
            "unhealthy_since",
            "unhealthySince",
            "unhealthy_detail",
            "unhealthyDetail",
            "profile_revision",
            "profileRevision",
            "awaiting_sign_in",
            "awaitingSignIn",
            "boot_error",
            "bootError",
            "labels",
            "metadata",
            "adjutant_version",
            "adjutantVersion",
            "reason",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            AgentId,
            AgentName,
            Runtime,
            PreviousState,
            State,
            Since,
            OccurredAt,
            Ready,
            Healthy,
            UnhealthyReason,
            UnhealthySince,
            UnhealthyDetail,
            ProfileRevision,
            AwaitingSignIn,
            BootError,
            Labels,
            Metadata,
            AdjutantVersion,
            Reason,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "meta" => Ok(GeneratedField::Meta),
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "agentName" | "agent_name" => Ok(GeneratedField::AgentName),
                            "runtime" => Ok(GeneratedField::Runtime),
                            "previousState" | "previous_state" => Ok(GeneratedField::PreviousState),
                            "state" => Ok(GeneratedField::State),
                            "since" => Ok(GeneratedField::Since),
                            "occurredAt" | "occurred_at" => Ok(GeneratedField::OccurredAt),
                            "ready" => Ok(GeneratedField::Ready),
                            "healthy" => Ok(GeneratedField::Healthy),
                            "unhealthyReason" | "unhealthy_reason" => Ok(GeneratedField::UnhealthyReason),
                            "unhealthySince" | "unhealthy_since" => Ok(GeneratedField::UnhealthySince),
                            "unhealthyDetail" | "unhealthy_detail" => Ok(GeneratedField::UnhealthyDetail),
                            "profileRevision" | "profile_revision" => Ok(GeneratedField::ProfileRevision),
                            "awaitingSignIn" | "awaiting_sign_in" => Ok(GeneratedField::AwaitingSignIn),
                            "bootError" | "boot_error" => Ok(GeneratedField::BootError),
                            "labels" => Ok(GeneratedField::Labels),
                            "metadata" => Ok(GeneratedField::Metadata),
                            "adjutantVersion" | "adjutant_version" => Ok(GeneratedField::AdjutantVersion),
                            "reason" => Ok(GeneratedField::Reason),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AgentStateChanged;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.AgentStateChanged")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AgentStateChanged, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut agent_id__ = None;
                let mut agent_name__ = None;
                let mut runtime__ = None;
                let mut previous_state__ = None;
                let mut state__ = None;
                let mut since__ = None;
                let mut occurred_at__ = None;
                let mut ready__ = None;
                let mut healthy__ = None;
                let mut unhealthy_reason__ = None;
                let mut unhealthy_since__ = None;
                let mut unhealthy_detail__ = None;
                let mut profile_revision__ = None;
                let mut awaiting_sign_in__ = None;
                let mut boot_error__ = None;
                let mut labels__ = None;
                let mut metadata__ = None;
                let mut adjutant_version__ = None;
                let mut reason__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AgentName => {
                            if agent_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentName"));
                            }
                            agent_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Runtime => {
                            if runtime__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runtime"));
                            }
                            runtime__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PreviousState => {
                            if previous_state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("previousState"));
                            }
                            previous_state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Since => {
                            if since__.is_some() {
                                return Err(serde::de::Error::duplicate_field("since"));
                            }
                            since__ = map_.next_value()?;
                        }
                        GeneratedField::OccurredAt => {
                            if occurred_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("occurredAt"));
                            }
                            occurred_at__ = map_.next_value()?;
                        }
                        GeneratedField::Ready => {
                            if ready__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ready"));
                            }
                            ready__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Healthy => {
                            if healthy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("healthy"));
                            }
                            healthy__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UnhealthyReason => {
                            if unhealthy_reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("unhealthyReason"));
                            }
                            unhealthy_reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UnhealthySince => {
                            if unhealthy_since__.is_some() {
                                return Err(serde::de::Error::duplicate_field("unhealthySince"));
                            }
                            unhealthy_since__ = map_.next_value()?;
                        }
                        GeneratedField::UnhealthyDetail => {
                            if unhealthy_detail__.is_some() {
                                return Err(serde::de::Error::duplicate_field("unhealthyDetail"));
                            }
                            unhealthy_detail__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProfileRevision => {
                            if profile_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("profileRevision"));
                            }
                            profile_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::AwaitingSignIn => {
                            if awaiting_sign_in__.is_some() {
                                return Err(serde::de::Error::duplicate_field("awaitingSignIn"));
                            }
                            awaiting_sign_in__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BootError => {
                            if boot_error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("bootError"));
                            }
                            boot_error__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::Metadata => {
                            if metadata__.is_some() {
                                return Err(serde::de::Error::duplicate_field("metadata"));
                            }
                            metadata__ = map_.next_value()?;
                        }
                        GeneratedField::AdjutantVersion => {
                            if adjutant_version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("adjutantVersion"));
                            }
                            adjutant_version__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AgentStateChanged {
                    meta: meta__,
                    agent_id: agent_id__.unwrap_or_default(),
                    agent_name: agent_name__.unwrap_or_default(),
                    runtime: runtime__.unwrap_or_default(),
                    previous_state: previous_state__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    since: since__,
                    occurred_at: occurred_at__,
                    ready: ready__.unwrap_or_default(),
                    healthy: healthy__.unwrap_or_default(),
                    unhealthy_reason: unhealthy_reason__.unwrap_or_default(),
                    unhealthy_since: unhealthy_since__,
                    unhealthy_detail: unhealthy_detail__.unwrap_or_default(),
                    profile_revision: profile_revision__.unwrap_or_default(),
                    awaiting_sign_in: awaiting_sign_in__.unwrap_or_default(),
                    boot_error: boot_error__.unwrap_or_default(),
                    labels: labels__.unwrap_or_default(),
                    metadata: metadata__,
                    adjutant_version: adjutant_version__.unwrap_or_default(),
                    reason: reason__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.AgentStateChanged", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for TokenCounts {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.input_tokens.is_some() {
            len += 1;
        }
        if self.output_tokens.is_some() {
            len += 1;
        }
        if self.total_tokens.is_some() {
            len += 1;
        }
        if self.cached_input_tokens.is_some() {
            len += 1;
        }
        if self.reasoning_tokens.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.TokenCounts", len)?;
        if let Some(v) = self.input_tokens.as_ref() {
            struct_ser.serialize_field("input_tokens", v)?;
        }
        if let Some(v) = self.output_tokens.as_ref() {
            struct_ser.serialize_field("output_tokens", v)?;
        }
        if let Some(v) = self.total_tokens.as_ref() {
            struct_ser.serialize_field("total_tokens", v)?;
        }
        if let Some(v) = self.cached_input_tokens.as_ref() {
            struct_ser.serialize_field("cached_input_tokens", v)?;
        }
        if let Some(v) = self.reasoning_tokens.as_ref() {
            struct_ser.serialize_field("reasoning_tokens", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for TokenCounts {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "input_tokens",
            "inputTokens",
            "output_tokens",
            "outputTokens",
            "total_tokens",
            "totalTokens",
            "cached_input_tokens",
            "cachedInputTokens",
            "reasoning_tokens",
            "reasoningTokens",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            InputTokens,
            OutputTokens,
            TotalTokens,
            CachedInputTokens,
            ReasoningTokens,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "inputTokens" | "input_tokens" => Ok(GeneratedField::InputTokens),
                            "outputTokens" | "output_tokens" => Ok(GeneratedField::OutputTokens),
                            "totalTokens" | "total_tokens" => Ok(GeneratedField::TotalTokens),
                            "cachedInputTokens" | "cached_input_tokens" => Ok(GeneratedField::CachedInputTokens),
                            "reasoningTokens" | "reasoning_tokens" => Ok(GeneratedField::ReasoningTokens),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = TokenCounts;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.TokenCounts")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<TokenCounts, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut input_tokens__ = None;
                let mut output_tokens__ = None;
                let mut total_tokens__ = None;
                let mut cached_input_tokens__ = None;
                let mut reasoning_tokens__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::InputTokens => {
                            if input_tokens__.is_some() {
                                return Err(serde::de::Error::duplicate_field("inputTokens"));
                            }
                            input_tokens__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::OutputTokens => {
                            if output_tokens__.is_some() {
                                return Err(serde::de::Error::duplicate_field("outputTokens"));
                            }
                            output_tokens__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::TotalTokens => {
                            if total_tokens__.is_some() {
                                return Err(serde::de::Error::duplicate_field("totalTokens"));
                            }
                            total_tokens__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::CachedInputTokens => {
                            if cached_input_tokens__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cachedInputTokens"));
                            }
                            cached_input_tokens__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::ReasoningTokens => {
                            if reasoning_tokens__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reasoningTokens"));
                            }
                            reasoning_tokens__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(TokenCounts {
                    input_tokens: input_tokens__,
                    output_tokens: output_tokens__,
                    total_tokens: total_tokens__,
                    cached_input_tokens: cached_input_tokens__,
                    reasoning_tokens: reasoning_tokens__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.TokenCounts", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for TurnFinished {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.meta.is_some() {
            len += 1;
        }
        if !self.agent_id.is_empty() {
            len += 1;
        }
        if !self.agent_name.is_empty() {
            len += 1;
        }
        if !self.runtime.is_empty() {
            len += 1;
        }
        if !self.harness.is_empty() {
            len += 1;
        }
        if !self.provider.is_empty() {
            len += 1;
        }
        if !self.account.is_empty() {
            len += 1;
        }
        if !self.model.is_empty() {
            len += 1;
        }
        if !self.session_id.is_empty() {
            len += 1;
        }
        if !self.turn_id.is_empty() {
            len += 1;
        }
        if !self.status.is_empty() {
            len += 1;
        }
        if self.duration.is_some() {
            len += 1;
        }
        if self.tokens.is_some() {
            len += 1;
        }
        if self.usage.is_some() {
            len += 1;
        }
        if self.finished_at.is_some() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        if !self.harness_version.is_empty() {
            len += 1;
        }
        if !self.adjutant_version.is_empty() {
            len += 1;
        }
        if !self.error.is_empty() {
            len += 1;
        }
        if self.started_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.TurnFinished", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.agent_name.is_empty() {
            struct_ser.serialize_field("agent_name", &self.agent_name)?;
        }
        if !self.runtime.is_empty() {
            struct_ser.serialize_field("runtime", &self.runtime)?;
        }
        if !self.harness.is_empty() {
            struct_ser.serialize_field("harness", &self.harness)?;
        }
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if !self.model.is_empty() {
            struct_ser.serialize_field("model", &self.model)?;
        }
        if !self.session_id.is_empty() {
            struct_ser.serialize_field("session_id", &self.session_id)?;
        }
        if !self.turn_id.is_empty() {
            struct_ser.serialize_field("turn_id", &self.turn_id)?;
        }
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if let Some(v) = self.duration.as_ref() {
            struct_ser.serialize_field("duration", v)?;
        }
        if let Some(v) = self.tokens.as_ref() {
            struct_ser.serialize_field("tokens", v)?;
        }
        if let Some(v) = self.usage.as_ref() {
            struct_ser.serialize_field("usage", v)?;
        }
        if let Some(v) = self.finished_at.as_ref() {
            struct_ser.serialize_field("finished_at", v)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        if !self.harness_version.is_empty() {
            struct_ser.serialize_field("harness_version", &self.harness_version)?;
        }
        if !self.adjutant_version.is_empty() {
            struct_ser.serialize_field("adjutant_version", &self.adjutant_version)?;
        }
        if !self.error.is_empty() {
            struct_ser.serialize_field("error", &self.error)?;
        }
        if let Some(v) = self.started_at.as_ref() {
            struct_ser.serialize_field("started_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for TurnFinished {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "agent_id",
            "agentId",
            "agent_name",
            "agentName",
            "runtime",
            "harness",
            "provider",
            "account",
            "model",
            "session_id",
            "sessionId",
            "turn_id",
            "turnId",
            "status",
            "duration",
            "tokens",
            "usage",
            "finished_at",
            "finishedAt",
            "labels",
            "metadata",
            "harness_version",
            "harnessVersion",
            "adjutant_version",
            "adjutantVersion",
            "error",
            "started_at",
            "startedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            AgentId,
            AgentName,
            Runtime,
            Harness,
            Provider,
            Account,
            Model,
            SessionId,
            TurnId,
            Status,
            Duration,
            Tokens,
            Usage,
            FinishedAt,
            Labels,
            Metadata,
            HarnessVersion,
            AdjutantVersion,
            Error,
            StartedAt,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "meta" => Ok(GeneratedField::Meta),
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "agentName" | "agent_name" => Ok(GeneratedField::AgentName),
                            "runtime" => Ok(GeneratedField::Runtime),
                            "harness" => Ok(GeneratedField::Harness),
                            "provider" => Ok(GeneratedField::Provider),
                            "account" => Ok(GeneratedField::Account),
                            "model" => Ok(GeneratedField::Model),
                            "sessionId" | "session_id" => Ok(GeneratedField::SessionId),
                            "turnId" | "turn_id" => Ok(GeneratedField::TurnId),
                            "status" => Ok(GeneratedField::Status),
                            "duration" => Ok(GeneratedField::Duration),
                            "tokens" => Ok(GeneratedField::Tokens),
                            "usage" => Ok(GeneratedField::Usage),
                            "finishedAt" | "finished_at" => Ok(GeneratedField::FinishedAt),
                            "labels" => Ok(GeneratedField::Labels),
                            "metadata" => Ok(GeneratedField::Metadata),
                            "harnessVersion" | "harness_version" => Ok(GeneratedField::HarnessVersion),
                            "adjutantVersion" | "adjutant_version" => Ok(GeneratedField::AdjutantVersion),
                            "error" => Ok(GeneratedField::Error),
                            "startedAt" | "started_at" => Ok(GeneratedField::StartedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = TurnFinished;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.TurnFinished")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<TurnFinished, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut agent_id__ = None;
                let mut agent_name__ = None;
                let mut runtime__ = None;
                let mut harness__ = None;
                let mut provider__ = None;
                let mut account__ = None;
                let mut model__ = None;
                let mut session_id__ = None;
                let mut turn_id__ = None;
                let mut status__ = None;
                let mut duration__ = None;
                let mut tokens__ = None;
                let mut usage__ = None;
                let mut finished_at__ = None;
                let mut labels__ = None;
                let mut metadata__ = None;
                let mut harness_version__ = None;
                let mut adjutant_version__ = None;
                let mut error__ = None;
                let mut started_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AgentName => {
                            if agent_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentName"));
                            }
                            agent_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Runtime => {
                            if runtime__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runtime"));
                            }
                            runtime__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Harness => {
                            if harness__.is_some() {
                                return Err(serde::de::Error::duplicate_field("harness"));
                            }
                            harness__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Account => {
                            if account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("account"));
                            }
                            account__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Model => {
                            if model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("model"));
                            }
                            model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SessionId => {
                            if session_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sessionId"));
                            }
                            session_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TurnId => {
                            if turn_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("turnId"));
                            }
                            turn_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Duration => {
                            if duration__.is_some() {
                                return Err(serde::de::Error::duplicate_field("duration"));
                            }
                            duration__ = map_.next_value()?;
                        }
                        GeneratedField::Tokens => {
                            if tokens__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tokens"));
                            }
                            tokens__ = map_.next_value()?;
                        }
                        GeneratedField::Usage => {
                            if usage__.is_some() {
                                return Err(serde::de::Error::duplicate_field("usage"));
                            }
                            usage__ = map_.next_value()?;
                        }
                        GeneratedField::FinishedAt => {
                            if finished_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("finishedAt"));
                            }
                            finished_at__ = map_.next_value()?;
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::Metadata => {
                            if metadata__.is_some() {
                                return Err(serde::de::Error::duplicate_field("metadata"));
                            }
                            metadata__ = map_.next_value()?;
                        }
                        GeneratedField::HarnessVersion => {
                            if harness_version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("harnessVersion"));
                            }
                            harness_version__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AdjutantVersion => {
                            if adjutant_version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("adjutantVersion"));
                            }
                            adjutant_version__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Error => {
                            if error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("error"));
                            }
                            error__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StartedAt => {
                            if started_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startedAt"));
                            }
                            started_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(TurnFinished {
                    meta: meta__,
                    agent_id: agent_id__.unwrap_or_default(),
                    agent_name: agent_name__.unwrap_or_default(),
                    runtime: runtime__.unwrap_or_default(),
                    harness: harness__.unwrap_or_default(),
                    provider: provider__.unwrap_or_default(),
                    account: account__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                    session_id: session_id__.unwrap_or_default(),
                    turn_id: turn_id__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    duration: duration__,
                    tokens: tokens__,
                    usage: usage__,
                    finished_at: finished_at__,
                    labels: labels__.unwrap_or_default(),
                    metadata: metadata__,
                    harness_version: harness_version__.unwrap_or_default(),
                    adjutant_version: adjutant_version__.unwrap_or_default(),
                    error: error__.unwrap_or_default(),
                    started_at: started_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.TurnFinished", FIELDS, GeneratedVisitor)
    }
}
