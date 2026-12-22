// @generated
impl serde::Serialize for AgentWake {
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
        if !self.wake_id.is_empty() {
            len += 1;
        }
        if !self.agent_id.is_empty() {
            len += 1;
        }
        if !self.schedule_id.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        if !self.prompt.is_empty() {
            len += 1;
        }
        if self.fired_at.is_some() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if self.context.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.AgentWake", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.wake_id.is_empty() {
            struct_ser.serialize_field("wake_id", &self.wake_id)?;
        }
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.schedule_id.is_empty() {
            struct_ser.serialize_field("schedule_id", &self.schedule_id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        if !self.prompt.is_empty() {
            struct_ser.serialize_field("prompt", &self.prompt)?;
        }
        if let Some(v) = self.fired_at.as_ref() {
            struct_ser.serialize_field("fired_at", v)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if let Some(v) = self.context.as_ref() {
            struct_ser.serialize_field("context", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AgentWake {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "wake_id",
            "wakeId",
            "agent_id",
            "agentId",
            "schedule_id",
            "scheduleId",
            "name",
            "reason",
            "prompt",
            "fired_at",
            "firedAt",
            "labels",
            "context",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            WakeId,
            AgentId,
            ScheduleId,
            Name,
            Reason,
            Prompt,
            FiredAt,
            Labels,
            Context,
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
                            "wakeId" | "wake_id" => Ok(GeneratedField::WakeId),
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "scheduleId" | "schedule_id" => Ok(GeneratedField::ScheduleId),
                            "name" => Ok(GeneratedField::Name),
                            "reason" => Ok(GeneratedField::Reason),
                            "prompt" => Ok(GeneratedField::Prompt),
                            "firedAt" | "fired_at" => Ok(GeneratedField::FiredAt),
                            "labels" => Ok(GeneratedField::Labels),
                            "context" => Ok(GeneratedField::Context),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AgentWake;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.AgentWake")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AgentWake, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut wake_id__ = None;
                let mut agent_id__ = None;
                let mut schedule_id__ = None;
                let mut name__ = None;
                let mut reason__ = None;
                let mut prompt__ = None;
                let mut fired_at__ = None;
                let mut labels__ = None;
                let mut context__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::WakeId => {
                            if wake_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("wakeId"));
                            }
                            wake_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ScheduleId => {
                            if schedule_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("scheduleId"));
                            }
                            schedule_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Prompt => {
                            if prompt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("prompt"));
                            }
                            prompt__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FiredAt => {
                            if fired_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("firedAt"));
                            }
                            fired_at__ = map_.next_value()?;
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::Context => {
                            if context__.is_some() {
                                return Err(serde::de::Error::duplicate_field("context"));
                            }
                            context__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AgentWake {
                    meta: meta__,
                    wake_id: wake_id__.unwrap_or_default(),
                    agent_id: agent_id__.unwrap_or_default(),
                    schedule_id: schedule_id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    reason: reason__.unwrap_or_default(),
                    prompt: prompt__.unwrap_or_default(),
                    fired_at: fired_at__,
                    labels: labels__.unwrap_or_default(),
                    context: context__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.AgentWake", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AppendWorkerTraceRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.attempt_id.is_empty() {
            len += 1;
        }
        if !self.events.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.AppendWorkerTraceRequest", len)?;
        if !self.attempt_id.is_empty() {
            struct_ser.serialize_field("attempt_id", &self.attempt_id)?;
        }
        if !self.events.is_empty() {
            struct_ser.serialize_field("events", &self.events)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AppendWorkerTraceRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "attempt_id",
            "attemptId",
            "events",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AttemptId,
            Events,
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
                            "attemptId" | "attempt_id" => Ok(GeneratedField::AttemptId),
                            "events" => Ok(GeneratedField::Events),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AppendWorkerTraceRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.AppendWorkerTraceRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AppendWorkerTraceRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut attempt_id__ = None;
                let mut events__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AttemptId => {
                            if attempt_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attemptId"));
                            }
                            attempt_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Events => {
                            if events__.is_some() {
                                return Err(serde::de::Error::duplicate_field("events"));
                            }
                            events__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AppendWorkerTraceRequest {
                    attempt_id: attempt_id__.unwrap_or_default(),
                    events: events__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.AppendWorkerTraceRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AppendWorkerTraceResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.accepted_through_seq != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.AppendWorkerTraceResponse", len)?;
        if self.accepted_through_seq != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("accepted_through_seq", ToString::to_string(&self.accepted_through_seq).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AppendWorkerTraceResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "accepted_through_seq",
            "acceptedThroughSeq",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AcceptedThroughSeq,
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
                            "acceptedThroughSeq" | "accepted_through_seq" => Ok(GeneratedField::AcceptedThroughSeq),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AppendWorkerTraceResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.AppendWorkerTraceResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AppendWorkerTraceResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut accepted_through_seq__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AcceptedThroughSeq => {
                            if accepted_through_seq__.is_some() {
                                return Err(serde::de::Error::duplicate_field("acceptedThroughSeq"));
                            }
                            accepted_through_seq__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AppendWorkerTraceResponse {
                    accepted_through_seq: accepted_through_seq__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.AppendWorkerTraceResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ApprovalSubject {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.kind.is_empty() {
            len += 1;
        }
        if !self.r#ref.is_empty() {
            len += 1;
        }
        if !self.digest.is_empty() {
            len += 1;
        }
        if !self.details.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.ApprovalSubject", len)?;
        if !self.kind.is_empty() {
            struct_ser.serialize_field("kind", &self.kind)?;
        }
        if !self.r#ref.is_empty() {
            struct_ser.serialize_field("ref", &self.r#ref)?;
        }
        if !self.digest.is_empty() {
            struct_ser.serialize_field("digest", &self.digest)?;
        }
        if !self.details.is_empty() {
            struct_ser.serialize_field("details", &self.details)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ApprovalSubject {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "kind",
            "ref",
            "digest",
            "details",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Kind,
            Ref,
            Digest,
            Details,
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
                            "kind" => Ok(GeneratedField::Kind),
                            "ref" => Ok(GeneratedField::Ref),
                            "digest" => Ok(GeneratedField::Digest),
                            "details" => Ok(GeneratedField::Details),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ApprovalSubject;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.ApprovalSubject")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ApprovalSubject, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut kind__ = None;
                let mut r#ref__ = None;
                let mut digest__ = None;
                let mut details__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Kind => {
                            if kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kind"));
                            }
                            kind__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Ref => {
                            if r#ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ref"));
                            }
                            r#ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Digest => {
                            if digest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("digest"));
                            }
                            digest__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Details => {
                            if details__.is_some() {
                                return Err(serde::de::Error::duplicate_field("details"));
                            }
                            details__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ApprovalSubject {
                    kind: kind__.unwrap_or_default(),
                    r#ref: r#ref__.unwrap_or_default(),
                    digest: digest__.unwrap_or_default(),
                    details: details__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.ApprovalSubject", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ApprovalSubjectDetail {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.key.is_empty() {
            len += 1;
        }
        if !self.label.is_empty() {
            len += 1;
        }
        if !self.value.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.ApprovalSubjectDetail", len)?;
        if !self.key.is_empty() {
            struct_ser.serialize_field("key", &self.key)?;
        }
        if !self.label.is_empty() {
            struct_ser.serialize_field("label", &self.label)?;
        }
        if !self.value.is_empty() {
            struct_ser.serialize_field("value", &self.value)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ApprovalSubjectDetail {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "key",
            "label",
            "value",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Key,
            Label,
            Value,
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
                            "key" => Ok(GeneratedField::Key),
                            "label" => Ok(GeneratedField::Label),
                            "value" => Ok(GeneratedField::Value),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ApprovalSubjectDetail;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.ApprovalSubjectDetail")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ApprovalSubjectDetail, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut key__ = None;
                let mut label__ = None;
                let mut value__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Key => {
                            if key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("key"));
                            }
                            key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Label => {
                            if label__.is_some() {
                                return Err(serde::de::Error::duplicate_field("label"));
                            }
                            label__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Value => {
                            if value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("value"));
                            }
                            value__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ApprovalSubjectDetail {
                    key: key__.unwrap_or_default(),
                    label: label__.unwrap_or_default(),
                    value: value__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.ApprovalSubjectDetail", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ItemGate {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.can_approve {
            len += 1;
        }
        if self.can_reject {
            len += 1;
        }
        if self.subject.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.ItemGate", len)?;
        if self.can_approve {
            struct_ser.serialize_field("can_approve", &self.can_approve)?;
        }
        if self.can_reject {
            struct_ser.serialize_field("can_reject", &self.can_reject)?;
        }
        if let Some(v) = self.subject.as_ref() {
            struct_ser.serialize_field("subject", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ItemGate {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "can_approve",
            "canApprove",
            "can_reject",
            "canReject",
            "subject",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            CanApprove,
            CanReject,
            Subject,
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
                            "canApprove" | "can_approve" => Ok(GeneratedField::CanApprove),
                            "canReject" | "can_reject" => Ok(GeneratedField::CanReject),
                            "subject" => Ok(GeneratedField::Subject),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ItemGate;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.ItemGate")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ItemGate, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut can_approve__ = None;
                let mut can_reject__ = None;
                let mut subject__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::CanApprove => {
                            if can_approve__.is_some() {
                                return Err(serde::de::Error::duplicate_field("canApprove"));
                            }
                            can_approve__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CanReject => {
                            if can_reject__.is_some() {
                                return Err(serde::de::Error::duplicate_field("canReject"));
                            }
                            can_reject__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Subject => {
                            if subject__.is_some() {
                                return Err(serde::de::Error::duplicate_field("subject"));
                            }
                            subject__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ItemGate {
                    can_approve: can_approve__.unwrap_or_default(),
                    can_reject: can_reject__.unwrap_or_default(),
                    subject: subject__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.ItemGate", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListWorkerTraceRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.attempt_id.is_empty() {
            len += 1;
        }
        if !self.page_token.is_empty() {
            len += 1;
        }
        if self.page_size != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.ListWorkerTraceRequest", len)?;
        if !self.attempt_id.is_empty() {
            struct_ser.serialize_field("attempt_id", &self.attempt_id)?;
        }
        if !self.page_token.is_empty() {
            struct_ser.serialize_field("page_token", &self.page_token)?;
        }
        if self.page_size != 0 {
            struct_ser.serialize_field("page_size", &self.page_size)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListWorkerTraceRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "attempt_id",
            "attemptId",
            "page_token",
            "pageToken",
            "page_size",
            "pageSize",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AttemptId,
            PageToken,
            PageSize,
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
                            "attemptId" | "attempt_id" => Ok(GeneratedField::AttemptId),
                            "pageToken" | "page_token" => Ok(GeneratedField::PageToken),
                            "pageSize" | "page_size" => Ok(GeneratedField::PageSize),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListWorkerTraceRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.ListWorkerTraceRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListWorkerTraceRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut attempt_id__ = None;
                let mut page_token__ = None;
                let mut page_size__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AttemptId => {
                            if attempt_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attemptId"));
                            }
                            attempt_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PageToken => {
                            if page_token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pageToken"));
                            }
                            page_token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PageSize => {
                            if page_size__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pageSize"));
                            }
                            page_size__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListWorkerTraceRequest {
                    attempt_id: attempt_id__.unwrap_or_default(),
                    page_token: page_token__.unwrap_or_default(),
                    page_size: page_size__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.ListWorkerTraceRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListWorkerTraceResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.events.is_empty() {
            len += 1;
        }
        if !self.next_page_token.is_empty() {
            len += 1;
        }
        if self.complete {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.ListWorkerTraceResponse", len)?;
        if !self.events.is_empty() {
            struct_ser.serialize_field("events", &self.events)?;
        }
        if !self.next_page_token.is_empty() {
            struct_ser.serialize_field("next_page_token", &self.next_page_token)?;
        }
        if self.complete {
            struct_ser.serialize_field("complete", &self.complete)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListWorkerTraceResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "events",
            "next_page_token",
            "nextPageToken",
            "complete",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Events,
            NextPageToken,
            Complete,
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
                            "events" => Ok(GeneratedField::Events),
                            "nextPageToken" | "next_page_token" => Ok(GeneratedField::NextPageToken),
                            "complete" => Ok(GeneratedField::Complete),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListWorkerTraceResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.ListWorkerTraceResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListWorkerTraceResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut events__ = None;
                let mut next_page_token__ = None;
                let mut complete__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Events => {
                            if events__.is_some() {
                                return Err(serde::de::Error::duplicate_field("events"));
                            }
                            events__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NextPageToken => {
                            if next_page_token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nextPageToken"));
                            }
                            next_page_token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Complete => {
                            if complete__.is_some() {
                                return Err(serde::de::Error::duplicate_field("complete"));
                            }
                            complete__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListWorkerTraceResponse {
                    events: events__.unwrap_or_default(),
                    next_page_token: next_page_token__.unwrap_or_default(),
                    complete: complete__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.ListWorkerTraceResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Milestone {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.id.is_empty() {
            len += 1;
        }
        if !self.key.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.description.is_empty() {
            len += 1;
        }
        if !self.scope_type.is_empty() {
            len += 1;
        }
        if !self.scope_id.is_empty() {
            len += 1;
        }
        if !self.status.is_empty() {
            len += 1;
        }
        if self.position != 0 {
            len += 1;
        }
        if self.target_date.is_some() {
            len += 1;
        }
        if self.completed_at.is_some() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.Milestone", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.key.is_empty() {
            struct_ser.serialize_field("key", &self.key)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.description.is_empty() {
            struct_ser.serialize_field("description", &self.description)?;
        }
        if !self.scope_type.is_empty() {
            struct_ser.serialize_field("scope_type", &self.scope_type)?;
        }
        if !self.scope_id.is_empty() {
            struct_ser.serialize_field("scope_id", &self.scope_id)?;
        }
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if self.position != 0 {
            struct_ser.serialize_field("position", &self.position)?;
        }
        if let Some(v) = self.target_date.as_ref() {
            struct_ser.serialize_field("target_date", v)?;
        }
        if let Some(v) = self.completed_at.as_ref() {
            struct_ser.serialize_field("completed_at", v)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Milestone {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "key",
            "name",
            "description",
            "scope_type",
            "scopeType",
            "scope_id",
            "scopeId",
            "status",
            "position",
            "target_date",
            "targetDate",
            "completed_at",
            "completedAt",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Key,
            Name,
            Description,
            ScopeType,
            ScopeId,
            Status,
            Position,
            TargetDate,
            CompletedAt,
            CreatedAt,
            UpdatedAt,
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
                            "id" => Ok(GeneratedField::Id),
                            "key" => Ok(GeneratedField::Key),
                            "name" => Ok(GeneratedField::Name),
                            "description" => Ok(GeneratedField::Description),
                            "scopeType" | "scope_type" => Ok(GeneratedField::ScopeType),
                            "scopeId" | "scope_id" => Ok(GeneratedField::ScopeId),
                            "status" => Ok(GeneratedField::Status),
                            "position" => Ok(GeneratedField::Position),
                            "targetDate" | "target_date" => Ok(GeneratedField::TargetDate),
                            "completedAt" | "completed_at" => Ok(GeneratedField::CompletedAt),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Milestone;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.Milestone")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Milestone, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut key__ = None;
                let mut name__ = None;
                let mut description__ = None;
                let mut scope_type__ = None;
                let mut scope_id__ = None;
                let mut status__ = None;
                let mut position__ = None;
                let mut target_date__ = None;
                let mut completed_at__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Key => {
                            if key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("key"));
                            }
                            key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Description => {
                            if description__.is_some() {
                                return Err(serde::de::Error::duplicate_field("description"));
                            }
                            description__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ScopeType => {
                            if scope_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("scopeType"));
                            }
                            scope_type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ScopeId => {
                            if scope_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("scopeId"));
                            }
                            scope_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Position => {
                            if position__.is_some() {
                                return Err(serde::de::Error::duplicate_field("position"));
                            }
                            position__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::TargetDate => {
                            if target_date__.is_some() {
                                return Err(serde::de::Error::duplicate_field("targetDate"));
                            }
                            target_date__ = map_.next_value()?;
                        }
                        GeneratedField::CompletedAt => {
                            if completed_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("completedAt"));
                            }
                            completed_at__ = map_.next_value()?;
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = map_.next_value()?;
                        }
                        GeneratedField::UpdatedAt => {
                            if updated_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updatedAt"));
                            }
                            updated_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Milestone {
                    id: id__.unwrap_or_default(),
                    key: key__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    description: description__.unwrap_or_default(),
                    scope_type: scope_type__.unwrap_or_default(),
                    scope_id: scope_id__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    position: position__.unwrap_or_default(),
                    target_date: target_date__,
                    completed_at: completed_at__,
                    created_at: created_at__,
                    updated_at: updated_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.Milestone", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for MilestoneActivated {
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
        if !self.milestone_id.is_empty() {
            len += 1;
        }
        if !self.key.is_empty() {
            len += 1;
        }
        if !self.scope_type.is_empty() {
            len += 1;
        }
        if !self.scope_id.is_empty() {
            len += 1;
        }
        if self.position != 0 {
            len += 1;
        }
        if self.actor.is_some() {
            len += 1;
        }
        if self.occurred_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.MilestoneActivated", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.milestone_id.is_empty() {
            struct_ser.serialize_field("milestone_id", &self.milestone_id)?;
        }
        if !self.key.is_empty() {
            struct_ser.serialize_field("key", &self.key)?;
        }
        if !self.scope_type.is_empty() {
            struct_ser.serialize_field("scope_type", &self.scope_type)?;
        }
        if !self.scope_id.is_empty() {
            struct_ser.serialize_field("scope_id", &self.scope_id)?;
        }
        if self.position != 0 {
            struct_ser.serialize_field("position", &self.position)?;
        }
        if let Some(v) = self.actor.as_ref() {
            struct_ser.serialize_field("actor", v)?;
        }
        if let Some(v) = self.occurred_at.as_ref() {
            struct_ser.serialize_field("occurred_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for MilestoneActivated {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "milestone_id",
            "milestoneId",
            "key",
            "scope_type",
            "scopeType",
            "scope_id",
            "scopeId",
            "position",
            "actor",
            "occurred_at",
            "occurredAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            MilestoneId,
            Key,
            ScopeType,
            ScopeId,
            Position,
            Actor,
            OccurredAt,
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
                            "milestoneId" | "milestone_id" => Ok(GeneratedField::MilestoneId),
                            "key" => Ok(GeneratedField::Key),
                            "scopeType" | "scope_type" => Ok(GeneratedField::ScopeType),
                            "scopeId" | "scope_id" => Ok(GeneratedField::ScopeId),
                            "position" => Ok(GeneratedField::Position),
                            "actor" => Ok(GeneratedField::Actor),
                            "occurredAt" | "occurred_at" => Ok(GeneratedField::OccurredAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = MilestoneActivated;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.MilestoneActivated")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<MilestoneActivated, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut milestone_id__ = None;
                let mut key__ = None;
                let mut scope_type__ = None;
                let mut scope_id__ = None;
                let mut position__ = None;
                let mut actor__ = None;
                let mut occurred_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::MilestoneId => {
                            if milestone_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("milestoneId"));
                            }
                            milestone_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Key => {
                            if key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("key"));
                            }
                            key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ScopeType => {
                            if scope_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("scopeType"));
                            }
                            scope_type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ScopeId => {
                            if scope_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("scopeId"));
                            }
                            scope_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Position => {
                            if position__.is_some() {
                                return Err(serde::de::Error::duplicate_field("position"));
                            }
                            position__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Actor => {
                            if actor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actor"));
                            }
                            actor__ = map_.next_value()?;
                        }
                        GeneratedField::OccurredAt => {
                            if occurred_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("occurredAt"));
                            }
                            occurred_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(MilestoneActivated {
                    meta: meta__,
                    milestone_id: milestone_id__.unwrap_or_default(),
                    key: key__.unwrap_or_default(),
                    scope_type: scope_type__.unwrap_or_default(),
                    scope_id: scope_id__.unwrap_or_default(),
                    position: position__.unwrap_or_default(),
                    actor: actor__,
                    occurred_at: occurred_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.MilestoneActivated", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for MilestoneCompleted {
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
        if !self.milestone_id.is_empty() {
            len += 1;
        }
        if !self.key.is_empty() {
            len += 1;
        }
        if !self.scope_type.is_empty() {
            len += 1;
        }
        if !self.scope_id.is_empty() {
            len += 1;
        }
        if !self.carry_over_milestone_id.is_empty() {
            len += 1;
        }
        if self.carried_count != 0 {
            len += 1;
        }
        if !self.promoted_milestone_id.is_empty() {
            len += 1;
        }
        if self.actor.is_some() {
            len += 1;
        }
        if self.occurred_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.MilestoneCompleted", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.milestone_id.is_empty() {
            struct_ser.serialize_field("milestone_id", &self.milestone_id)?;
        }
        if !self.key.is_empty() {
            struct_ser.serialize_field("key", &self.key)?;
        }
        if !self.scope_type.is_empty() {
            struct_ser.serialize_field("scope_type", &self.scope_type)?;
        }
        if !self.scope_id.is_empty() {
            struct_ser.serialize_field("scope_id", &self.scope_id)?;
        }
        if !self.carry_over_milestone_id.is_empty() {
            struct_ser.serialize_field("carry_over_milestone_id", &self.carry_over_milestone_id)?;
        }
        if self.carried_count != 0 {
            struct_ser.serialize_field("carried_count", &self.carried_count)?;
        }
        if !self.promoted_milestone_id.is_empty() {
            struct_ser.serialize_field("promoted_milestone_id", &self.promoted_milestone_id)?;
        }
        if let Some(v) = self.actor.as_ref() {
            struct_ser.serialize_field("actor", v)?;
        }
        if let Some(v) = self.occurred_at.as_ref() {
            struct_ser.serialize_field("occurred_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for MilestoneCompleted {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "milestone_id",
            "milestoneId",
            "key",
            "scope_type",
            "scopeType",
            "scope_id",
            "scopeId",
            "carry_over_milestone_id",
            "carryOverMilestoneId",
            "carried_count",
            "carriedCount",
            "promoted_milestone_id",
            "promotedMilestoneId",
            "actor",
            "occurred_at",
            "occurredAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            MilestoneId,
            Key,
            ScopeType,
            ScopeId,
            CarryOverMilestoneId,
            CarriedCount,
            PromotedMilestoneId,
            Actor,
            OccurredAt,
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
                            "milestoneId" | "milestone_id" => Ok(GeneratedField::MilestoneId),
                            "key" => Ok(GeneratedField::Key),
                            "scopeType" | "scope_type" => Ok(GeneratedField::ScopeType),
                            "scopeId" | "scope_id" => Ok(GeneratedField::ScopeId),
                            "carryOverMilestoneId" | "carry_over_milestone_id" => Ok(GeneratedField::CarryOverMilestoneId),
                            "carriedCount" | "carried_count" => Ok(GeneratedField::CarriedCount),
                            "promotedMilestoneId" | "promoted_milestone_id" => Ok(GeneratedField::PromotedMilestoneId),
                            "actor" => Ok(GeneratedField::Actor),
                            "occurredAt" | "occurred_at" => Ok(GeneratedField::OccurredAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = MilestoneCompleted;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.MilestoneCompleted")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<MilestoneCompleted, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut milestone_id__ = None;
                let mut key__ = None;
                let mut scope_type__ = None;
                let mut scope_id__ = None;
                let mut carry_over_milestone_id__ = None;
                let mut carried_count__ = None;
                let mut promoted_milestone_id__ = None;
                let mut actor__ = None;
                let mut occurred_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::MilestoneId => {
                            if milestone_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("milestoneId"));
                            }
                            milestone_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Key => {
                            if key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("key"));
                            }
                            key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ScopeType => {
                            if scope_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("scopeType"));
                            }
                            scope_type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ScopeId => {
                            if scope_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("scopeId"));
                            }
                            scope_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CarryOverMilestoneId => {
                            if carry_over_milestone_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("carryOverMilestoneId"));
                            }
                            carry_over_milestone_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CarriedCount => {
                            if carried_count__.is_some() {
                                return Err(serde::de::Error::duplicate_field("carriedCount"));
                            }
                            carried_count__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::PromotedMilestoneId => {
                            if promoted_milestone_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("promotedMilestoneId"));
                            }
                            promoted_milestone_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Actor => {
                            if actor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actor"));
                            }
                            actor__ = map_.next_value()?;
                        }
                        GeneratedField::OccurredAt => {
                            if occurred_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("occurredAt"));
                            }
                            occurred_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(MilestoneCompleted {
                    meta: meta__,
                    milestone_id: milestone_id__.unwrap_or_default(),
                    key: key__.unwrap_or_default(),
                    scope_type: scope_type__.unwrap_or_default(),
                    scope_id: scope_id__.unwrap_or_default(),
                    carry_over_milestone_id: carry_over_milestone_id__.unwrap_or_default(),
                    carried_count: carried_count__.unwrap_or_default(),
                    promoted_milestone_id: promoted_milestone_id__.unwrap_or_default(),
                    actor: actor__,
                    occurred_at: occurred_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.MilestoneCompleted", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Schedule {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.id.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.agent_id.is_empty() {
            len += 1;
        }
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.instance_id.is_empty() {
            len += 1;
        }
        if !self.cron_expr.is_empty() {
            len += 1;
        }
        if self.interval.is_some() {
            len += 1;
        }
        if self.run_at.is_some() {
            len += 1;
        }
        if !self.prompt.is_empty() {
            len += 1;
        }
        if !self.target.is_empty() {
            len += 1;
        }
        if self.enabled {
            len += 1;
        }
        if self.next_run_at.is_some() {
            len += 1;
        }
        if self.last_fired_at.is_some() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if self.payload.is_some() {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.Schedule", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.instance_id.is_empty() {
            struct_ser.serialize_field("instance_id", &self.instance_id)?;
        }
        if !self.cron_expr.is_empty() {
            struct_ser.serialize_field("cron_expr", &self.cron_expr)?;
        }
        if let Some(v) = self.interval.as_ref() {
            struct_ser.serialize_field("interval", v)?;
        }
        if let Some(v) = self.run_at.as_ref() {
            struct_ser.serialize_field("run_at", v)?;
        }
        if !self.prompt.is_empty() {
            struct_ser.serialize_field("prompt", &self.prompt)?;
        }
        if !self.target.is_empty() {
            struct_ser.serialize_field("target", &self.target)?;
        }
        if self.enabled {
            struct_ser.serialize_field("enabled", &self.enabled)?;
        }
        if let Some(v) = self.next_run_at.as_ref() {
            struct_ser.serialize_field("next_run_at", v)?;
        }
        if let Some(v) = self.last_fired_at.as_ref() {
            struct_ser.serialize_field("last_fired_at", v)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if let Some(v) = self.payload.as_ref() {
            struct_ser.serialize_field("payload", v)?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Schedule {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "name",
            "agent_id",
            "agentId",
            "project_id",
            "projectId",
            "instance_id",
            "instanceId",
            "cron_expr",
            "cronExpr",
            "interval",
            "run_at",
            "runAt",
            "prompt",
            "target",
            "enabled",
            "next_run_at",
            "nextRunAt",
            "last_fired_at",
            "lastFiredAt",
            "labels",
            "payload",
            "metadata",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Name,
            AgentId,
            ProjectId,
            InstanceId,
            CronExpr,
            Interval,
            RunAt,
            Prompt,
            Target,
            Enabled,
            NextRunAt,
            LastFiredAt,
            Labels,
            Payload,
            Metadata,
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
                            "id" => Ok(GeneratedField::Id),
                            "name" => Ok(GeneratedField::Name),
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "instanceId" | "instance_id" => Ok(GeneratedField::InstanceId),
                            "cronExpr" | "cron_expr" => Ok(GeneratedField::CronExpr),
                            "interval" => Ok(GeneratedField::Interval),
                            "runAt" | "run_at" => Ok(GeneratedField::RunAt),
                            "prompt" => Ok(GeneratedField::Prompt),
                            "target" => Ok(GeneratedField::Target),
                            "enabled" => Ok(GeneratedField::Enabled),
                            "nextRunAt" | "next_run_at" => Ok(GeneratedField::NextRunAt),
                            "lastFiredAt" | "last_fired_at" => Ok(GeneratedField::LastFiredAt),
                            "labels" => Ok(GeneratedField::Labels),
                            "payload" => Ok(GeneratedField::Payload),
                            "metadata" => Ok(GeneratedField::Metadata),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Schedule;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.Schedule")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Schedule, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut name__ = None;
                let mut agent_id__ = None;
                let mut project_id__ = None;
                let mut instance_id__ = None;
                let mut cron_expr__ = None;
                let mut interval__ = None;
                let mut run_at__ = None;
                let mut prompt__ = None;
                let mut target__ = None;
                let mut enabled__ = None;
                let mut next_run_at__ = None;
                let mut last_fired_at__ = None;
                let mut labels__ = None;
                let mut payload__ = None;
                let mut metadata__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProjectId => {
                            if project_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectId"));
                            }
                            project_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::InstanceId => {
                            if instance_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instanceId"));
                            }
                            instance_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CronExpr => {
                            if cron_expr__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cronExpr"));
                            }
                            cron_expr__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Interval => {
                            if interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interval"));
                            }
                            interval__ = map_.next_value()?;
                        }
                        GeneratedField::RunAt => {
                            if run_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runAt"));
                            }
                            run_at__ = map_.next_value()?;
                        }
                        GeneratedField::Prompt => {
                            if prompt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("prompt"));
                            }
                            prompt__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Target => {
                            if target__.is_some() {
                                return Err(serde::de::Error::duplicate_field("target"));
                            }
                            target__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Enabled => {
                            if enabled__.is_some() {
                                return Err(serde::de::Error::duplicate_field("enabled"));
                            }
                            enabled__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NextRunAt => {
                            if next_run_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nextRunAt"));
                            }
                            next_run_at__ = map_.next_value()?;
                        }
                        GeneratedField::LastFiredAt => {
                            if last_fired_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastFiredAt"));
                            }
                            last_fired_at__ = map_.next_value()?;
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::Payload => {
                            if payload__.is_some() {
                                return Err(serde::de::Error::duplicate_field("payload"));
                            }
                            payload__ = map_.next_value()?;
                        }
                        GeneratedField::Metadata => {
                            if metadata__.is_some() {
                                return Err(serde::de::Error::duplicate_field("metadata"));
                            }
                            metadata__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Schedule {
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    agent_id: agent_id__.unwrap_or_default(),
                    project_id: project_id__.unwrap_or_default(),
                    instance_id: instance_id__.unwrap_or_default(),
                    cron_expr: cron_expr__.unwrap_or_default(),
                    interval: interval__,
                    run_at: run_at__,
                    prompt: prompt__.unwrap_or_default(),
                    target: target__.unwrap_or_default(),
                    enabled: enabled__.unwrap_or_default(),
                    next_run_at: next_run_at__,
                    last_fired_at: last_fired_at__,
                    labels: labels__.unwrap_or_default(),
                    payload: payload__,
                    metadata: metadata__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.Schedule", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ScheduleFired {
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
        if !self.schedule_id.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.agent_id.is_empty() {
            len += 1;
        }
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.instance_id.is_empty() {
            len += 1;
        }
        if !self.prompt.is_empty() {
            len += 1;
        }
        if self.fired_at.is_some() {
            len += 1;
        }
        if self.attempt != 0 {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if self.payload.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.ScheduleFired", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.schedule_id.is_empty() {
            struct_ser.serialize_field("schedule_id", &self.schedule_id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.instance_id.is_empty() {
            struct_ser.serialize_field("instance_id", &self.instance_id)?;
        }
        if !self.prompt.is_empty() {
            struct_ser.serialize_field("prompt", &self.prompt)?;
        }
        if let Some(v) = self.fired_at.as_ref() {
            struct_ser.serialize_field("fired_at", v)?;
        }
        if self.attempt != 0 {
            struct_ser.serialize_field("attempt", &self.attempt)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if let Some(v) = self.payload.as_ref() {
            struct_ser.serialize_field("payload", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ScheduleFired {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "schedule_id",
            "scheduleId",
            "name",
            "agent_id",
            "agentId",
            "project_id",
            "projectId",
            "instance_id",
            "instanceId",
            "prompt",
            "fired_at",
            "firedAt",
            "attempt",
            "labels",
            "payload",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            ScheduleId,
            Name,
            AgentId,
            ProjectId,
            InstanceId,
            Prompt,
            FiredAt,
            Attempt,
            Labels,
            Payload,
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
                            "scheduleId" | "schedule_id" => Ok(GeneratedField::ScheduleId),
                            "name" => Ok(GeneratedField::Name),
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "instanceId" | "instance_id" => Ok(GeneratedField::InstanceId),
                            "prompt" => Ok(GeneratedField::Prompt),
                            "firedAt" | "fired_at" => Ok(GeneratedField::FiredAt),
                            "attempt" => Ok(GeneratedField::Attempt),
                            "labels" => Ok(GeneratedField::Labels),
                            "payload" => Ok(GeneratedField::Payload),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ScheduleFired;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.ScheduleFired")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ScheduleFired, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut schedule_id__ = None;
                let mut name__ = None;
                let mut agent_id__ = None;
                let mut project_id__ = None;
                let mut instance_id__ = None;
                let mut prompt__ = None;
                let mut fired_at__ = None;
                let mut attempt__ = None;
                let mut labels__ = None;
                let mut payload__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::ScheduleId => {
                            if schedule_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("scheduleId"));
                            }
                            schedule_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProjectId => {
                            if project_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectId"));
                            }
                            project_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::InstanceId => {
                            if instance_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instanceId"));
                            }
                            instance_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Prompt => {
                            if prompt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("prompt"));
                            }
                            prompt__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FiredAt => {
                            if fired_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("firedAt"));
                            }
                            fired_at__ = map_.next_value()?;
                        }
                        GeneratedField::Attempt => {
                            if attempt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attempt"));
                            }
                            attempt__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::Payload => {
                            if payload__.is_some() {
                                return Err(serde::de::Error::duplicate_field("payload"));
                            }
                            payload__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ScheduleFired {
                    meta: meta__,
                    schedule_id: schedule_id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    agent_id: agent_id__.unwrap_or_default(),
                    project_id: project_id__.unwrap_or_default(),
                    instance_id: instance_id__.unwrap_or_default(),
                    prompt: prompt__.unwrap_or_default(),
                    fired_at: fired_at__,
                    attempt: attempt__.unwrap_or_default(),
                    labels: labels__.unwrap_or_default(),
                    payload: payload__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.ScheduleFired", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SearchWorkItemsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.items.is_empty() {
            len += 1;
        }
        if self.total.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.SearchWorkItemsResponse", len)?;
        if !self.items.is_empty() {
            struct_ser.serialize_field("items", &self.items)?;
        }
        if let Some(v) = self.total.as_ref() {
            struct_ser.serialize_field("total", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SearchWorkItemsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "items",
            "total",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Items,
            Total,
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
                            "items" => Ok(GeneratedField::Items),
                            "total" => Ok(GeneratedField::Total),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SearchWorkItemsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.SearchWorkItemsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SearchWorkItemsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut items__ = None;
                let mut total__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Items => {
                            if items__.is_some() {
                                return Err(serde::de::Error::duplicate_field("items"));
                            }
                            items__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Total => {
                            if total__.is_some() {
                                return Err(serde::de::Error::duplicate_field("total"));
                            }
                            total__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SearchWorkItemsResponse {
                    items: items__.unwrap_or_default(),
                    total: total__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.SearchWorkItemsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WorkItemGate {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.can_approve {
            len += 1;
        }
        if self.can_reject {
            len += 1;
        }
        if self.release_target.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.WorkItemGate", len)?;
        if self.can_approve {
            struct_ser.serialize_field("can_approve", &self.can_approve)?;
        }
        if self.can_reject {
            struct_ser.serialize_field("can_reject", &self.can_reject)?;
        }
        if let Some(v) = self.release_target.as_ref() {
            struct_ser.serialize_field("release_target", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WorkItemGate {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "can_approve",
            "canApprove",
            "can_reject",
            "canReject",
            "release_target",
            "releaseTarget",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            CanApprove,
            CanReject,
            ReleaseTarget,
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
                            "canApprove" | "can_approve" => Ok(GeneratedField::CanApprove),
                            "canReject" | "can_reject" => Ok(GeneratedField::CanReject),
                            "releaseTarget" | "release_target" => Ok(GeneratedField::ReleaseTarget),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WorkItemGate;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.WorkItemGate")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WorkItemGate, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut can_approve__ = None;
                let mut can_reject__ = None;
                let mut release_target__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::CanApprove => {
                            if can_approve__.is_some() {
                                return Err(serde::de::Error::duplicate_field("canApprove"));
                            }
                            can_approve__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CanReject => {
                            if can_reject__.is_some() {
                                return Err(serde::de::Error::duplicate_field("canReject"));
                            }
                            can_reject__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ReleaseTarget => {
                            if release_target__.is_some() {
                                return Err(serde::de::Error::duplicate_field("releaseTarget"));
                            }
                            release_target__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WorkItemGate {
                    can_approve: can_approve__.unwrap_or_default(),
                    can_reject: can_reject__.unwrap_or_default(),
                    release_target: release_target__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.WorkItemGate", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WorkItemPullRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.forge.is_empty() {
            len += 1;
        }
        if !self.repo.is_empty() {
            len += 1;
        }
        if self.number != 0 {
            len += 1;
        }
        if !self.url.is_empty() {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if !self.combine_repo.is_empty() {
            len += 1;
        }
        if !self.combine_branch.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.WorkItemPullRequest", len)?;
        if !self.forge.is_empty() {
            struct_ser.serialize_field("forge", &self.forge)?;
        }
        if !self.repo.is_empty() {
            struct_ser.serialize_field("repo", &self.repo)?;
        }
        if self.number != 0 {
            struct_ser.serialize_field("number", &self.number)?;
        }
        if !self.url.is_empty() {
            struct_ser.serialize_field("url", &self.url)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if !self.combine_repo.is_empty() {
            struct_ser.serialize_field("combine_repo", &self.combine_repo)?;
        }
        if !self.combine_branch.is_empty() {
            struct_ser.serialize_field("combine_branch", &self.combine_branch)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WorkItemPullRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "forge",
            "repo",
            "number",
            "url",
            "state",
            "combine_repo",
            "combineRepo",
            "combine_branch",
            "combineBranch",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Forge,
            Repo,
            Number,
            Url,
            State,
            CombineRepo,
            CombineBranch,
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
                            "forge" => Ok(GeneratedField::Forge),
                            "repo" => Ok(GeneratedField::Repo),
                            "number" => Ok(GeneratedField::Number),
                            "url" => Ok(GeneratedField::Url),
                            "state" => Ok(GeneratedField::State),
                            "combineRepo" | "combine_repo" => Ok(GeneratedField::CombineRepo),
                            "combineBranch" | "combine_branch" => Ok(GeneratedField::CombineBranch),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WorkItemPullRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.WorkItemPullRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WorkItemPullRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut forge__ = None;
                let mut repo__ = None;
                let mut number__ = None;
                let mut url__ = None;
                let mut state__ = None;
                let mut combine_repo__ = None;
                let mut combine_branch__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Forge => {
                            if forge__.is_some() {
                                return Err(serde::de::Error::duplicate_field("forge"));
                            }
                            forge__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Repo => {
                            if repo__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repo"));
                            }
                            repo__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Number => {
                            if number__.is_some() {
                                return Err(serde::de::Error::duplicate_field("number"));
                            }
                            number__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Url => {
                            if url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("url"));
                            }
                            url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CombineRepo => {
                            if combine_repo__.is_some() {
                                return Err(serde::de::Error::duplicate_field("combineRepo"));
                            }
                            combine_repo__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CombineBranch => {
                            if combine_branch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("combineBranch"));
                            }
                            combine_branch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WorkItemPullRequest {
                    forge: forge__.unwrap_or_default(),
                    repo: repo__.unwrap_or_default(),
                    number: number__.unwrap_or_default(),
                    url: url__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    combine_repo: combine_repo__.unwrap_or_default(),
                    combine_branch: combine_branch__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.WorkItemPullRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WorkItemRef {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.id.is_empty() {
            len += 1;
        }
        if !self.instance_id.is_empty() {
            len += 1;
        }
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.title.is_empty() {
            len += 1;
        }
        if !self.current_step_id.is_empty() {
            len += 1;
        }
        if !self.priority.is_empty() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if self.fields.is_some() {
            len += 1;
        }
        if self.ui_config.is_some() {
            len += 1;
        }
        if !self.milestone_id.is_empty() {
            len += 1;
        }
        if !self.bucket.is_empty() {
            len += 1;
        }
        if self.rank != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.WorkItemRef", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.instance_id.is_empty() {
            struct_ser.serialize_field("instance_id", &self.instance_id)?;
        }
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.current_step_id.is_empty() {
            struct_ser.serialize_field("current_step_id", &self.current_step_id)?;
        }
        if !self.priority.is_empty() {
            struct_ser.serialize_field("priority", &self.priority)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if let Some(v) = self.fields.as_ref() {
            struct_ser.serialize_field("fields", v)?;
        }
        if let Some(v) = self.ui_config.as_ref() {
            struct_ser.serialize_field("ui_config", v)?;
        }
        if !self.milestone_id.is_empty() {
            struct_ser.serialize_field("milestone_id", &self.milestone_id)?;
        }
        if !self.bucket.is_empty() {
            struct_ser.serialize_field("bucket", &self.bucket)?;
        }
        if self.rank != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("rank", ToString::to_string(&self.rank).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WorkItemRef {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "instance_id",
            "instanceId",
            "project_id",
            "projectId",
            "title",
            "current_step_id",
            "currentStepId",
            "priority",
            "labels",
            "fields",
            "ui_config",
            "uiConfig",
            "milestone_id",
            "milestoneId",
            "bucket",
            "rank",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            InstanceId,
            ProjectId,
            Title,
            CurrentStepId,
            Priority,
            Labels,
            Fields,
            UiConfig,
            MilestoneId,
            Bucket,
            Rank,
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
                            "id" => Ok(GeneratedField::Id),
                            "instanceId" | "instance_id" => Ok(GeneratedField::InstanceId),
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "title" => Ok(GeneratedField::Title),
                            "currentStepId" | "current_step_id" => Ok(GeneratedField::CurrentStepId),
                            "priority" => Ok(GeneratedField::Priority),
                            "labels" => Ok(GeneratedField::Labels),
                            "fields" => Ok(GeneratedField::Fields),
                            "uiConfig" | "ui_config" => Ok(GeneratedField::UiConfig),
                            "milestoneId" | "milestone_id" => Ok(GeneratedField::MilestoneId),
                            "bucket" => Ok(GeneratedField::Bucket),
                            "rank" => Ok(GeneratedField::Rank),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WorkItemRef;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.WorkItemRef")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WorkItemRef, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut instance_id__ = None;
                let mut project_id__ = None;
                let mut title__ = None;
                let mut current_step_id__ = None;
                let mut priority__ = None;
                let mut labels__ = None;
                let mut fields__ = None;
                let mut ui_config__ = None;
                let mut milestone_id__ = None;
                let mut bucket__ = None;
                let mut rank__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::InstanceId => {
                            if instance_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instanceId"));
                            }
                            instance_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProjectId => {
                            if project_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectId"));
                            }
                            project_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CurrentStepId => {
                            if current_step_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("currentStepId"));
                            }
                            current_step_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Priority => {
                            if priority__.is_some() {
                                return Err(serde::de::Error::duplicate_field("priority"));
                            }
                            priority__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::Fields => {
                            if fields__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fields"));
                            }
                            fields__ = map_.next_value()?;
                        }
                        GeneratedField::UiConfig => {
                            if ui_config__.is_some() {
                                return Err(serde::de::Error::duplicate_field("uiConfig"));
                            }
                            ui_config__ = map_.next_value()?;
                        }
                        GeneratedField::MilestoneId => {
                            if milestone_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("milestoneId"));
                            }
                            milestone_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Bucket => {
                            if bucket__.is_some() {
                                return Err(serde::de::Error::duplicate_field("bucket"));
                            }
                            bucket__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Rank => {
                            if rank__.is_some() {
                                return Err(serde::de::Error::duplicate_field("rank"));
                            }
                            rank__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WorkItemRef {
                    id: id__.unwrap_or_default(),
                    instance_id: instance_id__.unwrap_or_default(),
                    project_id: project_id__.unwrap_or_default(),
                    title: title__.unwrap_or_default(),
                    current_step_id: current_step_id__.unwrap_or_default(),
                    priority: priority__.unwrap_or_default(),
                    labels: labels__.unwrap_or_default(),
                    fields: fields__,
                    ui_config: ui_config__,
                    milestone_id: milestone_id__.unwrap_or_default(),
                    bucket: bucket__.unwrap_or_default(),
                    rank: rank__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.WorkItemRef", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WorkItemRow {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.id.is_empty() {
            len += 1;
        }
        if !self.title.is_empty() {
            len += 1;
        }
        if !self.instance_id.is_empty() {
            len += 1;
        }
        if !self.instance_name.is_empty() {
            len += 1;
        }
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.project_name.is_empty() {
            len += 1;
        }
        if !self.template_id.is_empty() {
            len += 1;
        }
        if !self.template_key.is_empty() {
            len += 1;
        }
        if !self.current_step_id.is_empty() {
            len += 1;
        }
        if !self.status.is_empty() {
            len += 1;
        }
        if !self.tone.is_empty() {
            len += 1;
        }
        if !self.step_type.is_empty() {
            len += 1;
        }
        if self.is_terminal.is_some() {
            len += 1;
        }
        if !self.assigned_agent_id.is_empty() {
            len += 1;
        }
        if !self.action_kind.is_empty() {
            len += 1;
        }
        if !self.priority.is_empty() {
            len += 1;
        }
        if !self.requester.is_empty() {
            len += 1;
        }
        if !self.due_at.is_empty() {
            len += 1;
        }
        if self.action_urls_count != 0 {
            len += 1;
        }
        if !self.url.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        if self.pr.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.WorkItemRow", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.instance_id.is_empty() {
            struct_ser.serialize_field("instance_id", &self.instance_id)?;
        }
        if !self.instance_name.is_empty() {
            struct_ser.serialize_field("instance_name", &self.instance_name)?;
        }
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.project_name.is_empty() {
            struct_ser.serialize_field("project_name", &self.project_name)?;
        }
        if !self.template_id.is_empty() {
            struct_ser.serialize_field("template_id", &self.template_id)?;
        }
        if !self.template_key.is_empty() {
            struct_ser.serialize_field("template_key", &self.template_key)?;
        }
        if !self.current_step_id.is_empty() {
            struct_ser.serialize_field("current_step_id", &self.current_step_id)?;
        }
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if !self.tone.is_empty() {
            struct_ser.serialize_field("tone", &self.tone)?;
        }
        if !self.step_type.is_empty() {
            struct_ser.serialize_field("step_type", &self.step_type)?;
        }
        if let Some(v) = self.is_terminal.as_ref() {
            struct_ser.serialize_field("is_terminal", v)?;
        }
        if !self.assigned_agent_id.is_empty() {
            struct_ser.serialize_field("assigned_agent_id", &self.assigned_agent_id)?;
        }
        if !self.action_kind.is_empty() {
            struct_ser.serialize_field("action_kind", &self.action_kind)?;
        }
        if !self.priority.is_empty() {
            struct_ser.serialize_field("priority", &self.priority)?;
        }
        if !self.requester.is_empty() {
            struct_ser.serialize_field("requester", &self.requester)?;
        }
        if !self.due_at.is_empty() {
            struct_ser.serialize_field("due_at", &self.due_at)?;
        }
        if self.action_urls_count != 0 {
            struct_ser.serialize_field("action_urls_count", &self.action_urls_count)?;
        }
        if !self.url.is_empty() {
            struct_ser.serialize_field("url", &self.url)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        if let Some(v) = self.pr.as_ref() {
            struct_ser.serialize_field("pr", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WorkItemRow {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "title",
            "instance_id",
            "instanceId",
            "instance_name",
            "instanceName",
            "project_id",
            "projectId",
            "project_name",
            "projectName",
            "template_id",
            "templateId",
            "template_key",
            "templateKey",
            "current_step_id",
            "currentStepId",
            "status",
            "tone",
            "step_type",
            "stepType",
            "is_terminal",
            "isTerminal",
            "assigned_agent_id",
            "assignedAgentId",
            "action_kind",
            "actionKind",
            "priority",
            "requester",
            "due_at",
            "dueAt",
            "action_urls_count",
            "actionUrlsCount",
            "url",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
            "pr",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Title,
            InstanceId,
            InstanceName,
            ProjectId,
            ProjectName,
            TemplateId,
            TemplateKey,
            CurrentStepId,
            Status,
            Tone,
            StepType,
            IsTerminal,
            AssignedAgentId,
            ActionKind,
            Priority,
            Requester,
            DueAt,
            ActionUrlsCount,
            Url,
            CreatedAt,
            UpdatedAt,
            Pr,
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
                            "id" => Ok(GeneratedField::Id),
                            "title" => Ok(GeneratedField::Title),
                            "instanceId" | "instance_id" => Ok(GeneratedField::InstanceId),
                            "instanceName" | "instance_name" => Ok(GeneratedField::InstanceName),
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "projectName" | "project_name" => Ok(GeneratedField::ProjectName),
                            "templateId" | "template_id" => Ok(GeneratedField::TemplateId),
                            "templateKey" | "template_key" => Ok(GeneratedField::TemplateKey),
                            "currentStepId" | "current_step_id" => Ok(GeneratedField::CurrentStepId),
                            "status" => Ok(GeneratedField::Status),
                            "tone" => Ok(GeneratedField::Tone),
                            "stepType" | "step_type" => Ok(GeneratedField::StepType),
                            "isTerminal" | "is_terminal" => Ok(GeneratedField::IsTerminal),
                            "assignedAgentId" | "assigned_agent_id" => Ok(GeneratedField::AssignedAgentId),
                            "actionKind" | "action_kind" => Ok(GeneratedField::ActionKind),
                            "priority" => Ok(GeneratedField::Priority),
                            "requester" => Ok(GeneratedField::Requester),
                            "dueAt" | "due_at" => Ok(GeneratedField::DueAt),
                            "actionUrlsCount" | "action_urls_count" => Ok(GeneratedField::ActionUrlsCount),
                            "url" => Ok(GeneratedField::Url),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            "pr" => Ok(GeneratedField::Pr),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WorkItemRow;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.WorkItemRow")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WorkItemRow, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut title__ = None;
                let mut instance_id__ = None;
                let mut instance_name__ = None;
                let mut project_id__ = None;
                let mut project_name__ = None;
                let mut template_id__ = None;
                let mut template_key__ = None;
                let mut current_step_id__ = None;
                let mut status__ = None;
                let mut tone__ = None;
                let mut step_type__ = None;
                let mut is_terminal__ = None;
                let mut assigned_agent_id__ = None;
                let mut action_kind__ = None;
                let mut priority__ = None;
                let mut requester__ = None;
                let mut due_at__ = None;
                let mut action_urls_count__ = None;
                let mut url__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                let mut pr__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::InstanceId => {
                            if instance_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instanceId"));
                            }
                            instance_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::InstanceName => {
                            if instance_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instanceName"));
                            }
                            instance_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProjectId => {
                            if project_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectId"));
                            }
                            project_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProjectName => {
                            if project_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectName"));
                            }
                            project_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TemplateId => {
                            if template_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("templateId"));
                            }
                            template_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TemplateKey => {
                            if template_key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("templateKey"));
                            }
                            template_key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CurrentStepId => {
                            if current_step_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("currentStepId"));
                            }
                            current_step_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tone => {
                            if tone__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tone"));
                            }
                            tone__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StepType => {
                            if step_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stepType"));
                            }
                            step_type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::IsTerminal => {
                            if is_terminal__.is_some() {
                                return Err(serde::de::Error::duplicate_field("isTerminal"));
                            }
                            is_terminal__ = map_.next_value()?;
                        }
                        GeneratedField::AssignedAgentId => {
                            if assigned_agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("assignedAgentId"));
                            }
                            assigned_agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ActionKind => {
                            if action_kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actionKind"));
                            }
                            action_kind__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Priority => {
                            if priority__.is_some() {
                                return Err(serde::de::Error::duplicate_field("priority"));
                            }
                            priority__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Requester => {
                            if requester__.is_some() {
                                return Err(serde::de::Error::duplicate_field("requester"));
                            }
                            requester__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DueAt => {
                            if due_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("dueAt"));
                            }
                            due_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ActionUrlsCount => {
                            if action_urls_count__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actionUrlsCount"));
                            }
                            action_urls_count__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Url => {
                            if url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("url"));
                            }
                            url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = map_.next_value()?;
                        }
                        GeneratedField::UpdatedAt => {
                            if updated_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updatedAt"));
                            }
                            updated_at__ = map_.next_value()?;
                        }
                        GeneratedField::Pr => {
                            if pr__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pr"));
                            }
                            pr__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WorkItemRow {
                    id: id__.unwrap_or_default(),
                    title: title__.unwrap_or_default(),
                    instance_id: instance_id__.unwrap_or_default(),
                    instance_name: instance_name__.unwrap_or_default(),
                    project_id: project_id__.unwrap_or_default(),
                    project_name: project_name__.unwrap_or_default(),
                    template_id: template_id__.unwrap_or_default(),
                    template_key: template_key__.unwrap_or_default(),
                    current_step_id: current_step_id__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    tone: tone__.unwrap_or_default(),
                    step_type: step_type__.unwrap_or_default(),
                    is_terminal: is_terminal__,
                    assigned_agent_id: assigned_agent_id__.unwrap_or_default(),
                    action_kind: action_kind__.unwrap_or_default(),
                    priority: priority__.unwrap_or_default(),
                    requester: requester__.unwrap_or_default(),
                    due_at: due_at__.unwrap_or_default(),
                    action_urls_count: action_urls_count__.unwrap_or_default(),
                    url: url__.unwrap_or_default(),
                    created_at: created_at__,
                    updated_at: updated_at__,
                    pr: pr__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.WorkItemRow", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WorkItemTransitioned {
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
        if !self.work_item_id.is_empty() {
            len += 1;
        }
        if !self.instance_id.is_empty() {
            len += 1;
        }
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.template_id.is_empty() {
            len += 1;
        }
        if !self.from_step_id.is_empty() {
            len += 1;
        }
        if !self.to_step_id.is_empty() {
            len += 1;
        }
        if !self.transition_id.is_empty() {
            len += 1;
        }
        if self.actor.is_some() {
            len += 1;
        }
        if self.occurred_at.is_some() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if self.fields.is_some() {
            len += 1;
        }
        if self.hook_config.is_some() {
            len += 1;
        }
        if self.payload.is_some() {
            len += 1;
        }
        if self.attachments.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.WorkItemTransitioned", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.work_item_id.is_empty() {
            struct_ser.serialize_field("work_item_id", &self.work_item_id)?;
        }
        if !self.instance_id.is_empty() {
            struct_ser.serialize_field("instance_id", &self.instance_id)?;
        }
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.template_id.is_empty() {
            struct_ser.serialize_field("template_id", &self.template_id)?;
        }
        if !self.from_step_id.is_empty() {
            struct_ser.serialize_field("from_step_id", &self.from_step_id)?;
        }
        if !self.to_step_id.is_empty() {
            struct_ser.serialize_field("to_step_id", &self.to_step_id)?;
        }
        if !self.transition_id.is_empty() {
            struct_ser.serialize_field("transition_id", &self.transition_id)?;
        }
        if let Some(v) = self.actor.as_ref() {
            struct_ser.serialize_field("actor", v)?;
        }
        if let Some(v) = self.occurred_at.as_ref() {
            struct_ser.serialize_field("occurred_at", v)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if let Some(v) = self.fields.as_ref() {
            struct_ser.serialize_field("fields", v)?;
        }
        if let Some(v) = self.hook_config.as_ref() {
            struct_ser.serialize_field("hook_config", v)?;
        }
        if let Some(v) = self.payload.as_ref() {
            struct_ser.serialize_field("payload", v)?;
        }
        if let Some(v) = self.attachments.as_ref() {
            struct_ser.serialize_field("attachments", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WorkItemTransitioned {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "work_item_id",
            "workItemId",
            "instance_id",
            "instanceId",
            "project_id",
            "projectId",
            "template_id",
            "templateId",
            "from_step_id",
            "fromStepId",
            "to_step_id",
            "toStepId",
            "transition_id",
            "transitionId",
            "actor",
            "occurred_at",
            "occurredAt",
            "labels",
            "fields",
            "hook_config",
            "hookConfig",
            "payload",
            "attachments",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            WorkItemId,
            InstanceId,
            ProjectId,
            TemplateId,
            FromStepId,
            ToStepId,
            TransitionId,
            Actor,
            OccurredAt,
            Labels,
            Fields,
            HookConfig,
            Payload,
            Attachments,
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
                            "workItemId" | "work_item_id" => Ok(GeneratedField::WorkItemId),
                            "instanceId" | "instance_id" => Ok(GeneratedField::InstanceId),
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "templateId" | "template_id" => Ok(GeneratedField::TemplateId),
                            "fromStepId" | "from_step_id" => Ok(GeneratedField::FromStepId),
                            "toStepId" | "to_step_id" => Ok(GeneratedField::ToStepId),
                            "transitionId" | "transition_id" => Ok(GeneratedField::TransitionId),
                            "actor" => Ok(GeneratedField::Actor),
                            "occurredAt" | "occurred_at" => Ok(GeneratedField::OccurredAt),
                            "labels" => Ok(GeneratedField::Labels),
                            "fields" => Ok(GeneratedField::Fields),
                            "hookConfig" | "hook_config" => Ok(GeneratedField::HookConfig),
                            "payload" => Ok(GeneratedField::Payload),
                            "attachments" => Ok(GeneratedField::Attachments),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WorkItemTransitioned;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.WorkItemTransitioned")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WorkItemTransitioned, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut work_item_id__ = None;
                let mut instance_id__ = None;
                let mut project_id__ = None;
                let mut template_id__ = None;
                let mut from_step_id__ = None;
                let mut to_step_id__ = None;
                let mut transition_id__ = None;
                let mut actor__ = None;
                let mut occurred_at__ = None;
                let mut labels__ = None;
                let mut fields__ = None;
                let mut hook_config__ = None;
                let mut payload__ = None;
                let mut attachments__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::WorkItemId => {
                            if work_item_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("workItemId"));
                            }
                            work_item_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::InstanceId => {
                            if instance_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instanceId"));
                            }
                            instance_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProjectId => {
                            if project_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectId"));
                            }
                            project_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TemplateId => {
                            if template_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("templateId"));
                            }
                            template_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FromStepId => {
                            if from_step_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fromStepId"));
                            }
                            from_step_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ToStepId => {
                            if to_step_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("toStepId"));
                            }
                            to_step_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TransitionId => {
                            if transition_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("transitionId"));
                            }
                            transition_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Actor => {
                            if actor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actor"));
                            }
                            actor__ = map_.next_value()?;
                        }
                        GeneratedField::OccurredAt => {
                            if occurred_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("occurredAt"));
                            }
                            occurred_at__ = map_.next_value()?;
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::Fields => {
                            if fields__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fields"));
                            }
                            fields__ = map_.next_value()?;
                        }
                        GeneratedField::HookConfig => {
                            if hook_config__.is_some() {
                                return Err(serde::de::Error::duplicate_field("hookConfig"));
                            }
                            hook_config__ = map_.next_value()?;
                        }
                        GeneratedField::Payload => {
                            if payload__.is_some() {
                                return Err(serde::de::Error::duplicate_field("payload"));
                            }
                            payload__ = map_.next_value()?;
                        }
                        GeneratedField::Attachments => {
                            if attachments__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attachments"));
                            }
                            attachments__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WorkItemTransitioned {
                    meta: meta__,
                    work_item_id: work_item_id__.unwrap_or_default(),
                    instance_id: instance_id__.unwrap_or_default(),
                    project_id: project_id__.unwrap_or_default(),
                    template_id: template_id__.unwrap_or_default(),
                    from_step_id: from_step_id__.unwrap_or_default(),
                    to_step_id: to_step_id__.unwrap_or_default(),
                    transition_id: transition_id__.unwrap_or_default(),
                    actor: actor__,
                    occurred_at: occurred_at__,
                    labels: labels__.unwrap_or_default(),
                    fields: fields__,
                    hook_config: hook_config__,
                    payload: payload__,
                    attachments: attachments__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.WorkItemTransitioned", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WorkerTraceAppendError {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.code != 0 {
            len += 1;
        }
        if !self.message.is_empty() {
            len += 1;
        }
        if self.accepted_through_seq != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.WorkerTraceAppendError", len)?;
        if self.code != 0 {
            let v = WorkerTraceErrorCode::try_from(self.code)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.code)))?;
            struct_ser.serialize_field("code", &v)?;
        }
        if !self.message.is_empty() {
            struct_ser.serialize_field("message", &self.message)?;
        }
        if self.accepted_through_seq != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("accepted_through_seq", ToString::to_string(&self.accepted_through_seq).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WorkerTraceAppendError {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "code",
            "message",
            "accepted_through_seq",
            "acceptedThroughSeq",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Code,
            Message,
            AcceptedThroughSeq,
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
                            "code" => Ok(GeneratedField::Code),
                            "message" => Ok(GeneratedField::Message),
                            "acceptedThroughSeq" | "accepted_through_seq" => Ok(GeneratedField::AcceptedThroughSeq),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WorkerTraceAppendError;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.WorkerTraceAppendError")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WorkerTraceAppendError, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut code__ = None;
                let mut message__ = None;
                let mut accepted_through_seq__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Code => {
                            if code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("code"));
                            }
                            code__ = Some(map_.next_value::<WorkerTraceErrorCode>()? as i32);
                        }
                        GeneratedField::Message => {
                            if message__.is_some() {
                                return Err(serde::de::Error::duplicate_field("message"));
                            }
                            message__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AcceptedThroughSeq => {
                            if accepted_through_seq__.is_some() {
                                return Err(serde::de::Error::duplicate_field("acceptedThroughSeq"));
                            }
                            accepted_through_seq__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WorkerTraceAppendError {
                    code: code__.unwrap_or_default(),
                    message: message__.unwrap_or_default(),
                    accepted_through_seq: accepted_through_seq__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.WorkerTraceAppendError", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WorkerTraceErrorCode {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "WORKER_TRACE_ERROR_CODE_UNSPECIFIED",
            Self::Conflict => "WORKER_TRACE_ERROR_CODE_CONFLICT",
            Self::Gap => "WORKER_TRACE_ERROR_CODE_GAP",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for WorkerTraceErrorCode {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "WORKER_TRACE_ERROR_CODE_UNSPECIFIED",
            "WORKER_TRACE_ERROR_CODE_CONFLICT",
            "WORKER_TRACE_ERROR_CODE_GAP",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WorkerTraceErrorCode;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "WORKER_TRACE_ERROR_CODE_UNSPECIFIED" => Ok(WorkerTraceErrorCode::Unspecified),
                    "WORKER_TRACE_ERROR_CODE_CONFLICT" => Ok(WorkerTraceErrorCode::Conflict),
                    "WORKER_TRACE_ERROR_CODE_GAP" => Ok(WorkerTraceErrorCode::Gap),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
