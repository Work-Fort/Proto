// @generated
impl serde::Serialize for ActionSummary {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.assigned_count.is_some() {
            len += 1;
        }
        if self.approval_count.is_some() {
            len += 1;
        }
        if self.total_count.is_some() {
            len += 1;
        }
        if self.due_soon_count.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.ActionSummary", len)?;
        if let Some(v) = self.assigned_count.as_ref() {
            struct_ser.serialize_field("assigned_count", v)?;
        }
        if let Some(v) = self.approval_count.as_ref() {
            struct_ser.serialize_field("approval_count", v)?;
        }
        if let Some(v) = self.total_count.as_ref() {
            struct_ser.serialize_field("total_count", v)?;
        }
        if let Some(v) = self.due_soon_count.as_ref() {
            struct_ser.serialize_field("due_soon_count", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ActionSummary {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "assigned_count",
            "assignedCount",
            "approval_count",
            "approvalCount",
            "total_count",
            "totalCount",
            "due_soon_count",
            "dueSoonCount",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AssignedCount,
            ApprovalCount,
            TotalCount,
            DueSoonCount,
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
                            "assignedCount" | "assigned_count" => Ok(GeneratedField::AssignedCount),
                            "approvalCount" | "approval_count" => Ok(GeneratedField::ApprovalCount),
                            "totalCount" | "total_count" => Ok(GeneratedField::TotalCount),
                            "dueSoonCount" | "due_soon_count" => Ok(GeneratedField::DueSoonCount),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ActionSummary;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.ActionSummary")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ActionSummary, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut assigned_count__ = None;
                let mut approval_count__ = None;
                let mut total_count__ = None;
                let mut due_soon_count__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AssignedCount => {
                            if assigned_count__.is_some() {
                                return Err(serde::de::Error::duplicate_field("assignedCount"));
                            }
                            assigned_count__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::ApprovalCount => {
                            if approval_count__.is_some() {
                                return Err(serde::de::Error::duplicate_field("approvalCount"));
                            }
                            approval_count__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::TotalCount => {
                            if total_count__.is_some() {
                                return Err(serde::de::Error::duplicate_field("totalCount"));
                            }
                            total_count__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::DueSoonCount => {
                            if due_soon_count__.is_some() {
                                return Err(serde::de::Error::duplicate_field("dueSoonCount"));
                            }
                            due_soon_count__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ActionSummary {
                    assigned_count: assigned_count__,
                    approval_count: approval_count__,
                    total_count: total_count__,
                    due_soon_count: due_soon_count__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.ActionSummary", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ActiveHoldResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.active.is_some() {
            len += 1;
        }
        if self.hold.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.ActiveHoldResponse", len)?;
        if let Some(v) = self.active.as_ref() {
            struct_ser.serialize_field("active", v)?;
        }
        if let Some(v) = self.hold.as_ref() {
            struct_ser.serialize_field("hold", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ActiveHoldResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "active",
            "hold",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Active,
            Hold,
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
                            "active" => Ok(GeneratedField::Active),
                            "hold" => Ok(GeneratedField::Hold),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ActiveHoldResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.ActiveHoldResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ActiveHoldResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut active__ = None;
                let mut hold__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Active => {
                            if active__.is_some() {
                                return Err(serde::de::Error::duplicate_field("active"));
                            }
                            active__ = map_.next_value()?;
                        }
                        GeneratedField::Hold => {
                            if hold__.is_some() {
                                return Err(serde::de::Error::duplicate_field("hold"));
                            }
                            hold__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ActiveHoldResponse {
                    active: active__,
                    hold: hold__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.ActiveHoldResponse", FIELDS, GeneratedVisitor)
    }
}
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
impl serde::Serialize for ApproveWorkItemRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.agent_id.is_empty() {
            len += 1;
        }
        if !self.comment.is_empty() {
            len += 1;
        }
        if self.commit.is_some() {
            len += 1;
        }
        if self.fields_patch.is_some() {
            len += 1;
        }
        if !self.transition_id.is_empty() {
            len += 1;
        }
        if !self.subject_digest.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.ApproveWorkItemRequest", len)?;
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.comment.is_empty() {
            struct_ser.serialize_field("comment", &self.comment)?;
        }
        if let Some(v) = self.commit.as_ref() {
            struct_ser.serialize_field("commit", v)?;
        }
        if let Some(v) = self.fields_patch.as_ref() {
            struct_ser.serialize_field("fields_patch", v)?;
        }
        if !self.transition_id.is_empty() {
            struct_ser.serialize_field("transition_id", &self.transition_id)?;
        }
        if !self.subject_digest.is_empty() {
            struct_ser.serialize_field("subject_digest", &self.subject_digest)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ApproveWorkItemRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "agent_id",
            "agentId",
            "comment",
            "commit",
            "fields_patch",
            "fieldsPatch",
            "transition_id",
            "transitionId",
            "subject_digest",
            "subjectDigest",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AgentId,
            Comment,
            Commit,
            FieldsPatch,
            TransitionId,
            SubjectDigest,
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
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "comment" => Ok(GeneratedField::Comment),
                            "commit" => Ok(GeneratedField::Commit),
                            "fieldsPatch" | "fields_patch" => Ok(GeneratedField::FieldsPatch),
                            "transitionId" | "transition_id" => Ok(GeneratedField::TransitionId),
                            "subjectDigest" | "subject_digest" => Ok(GeneratedField::SubjectDigest),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ApproveWorkItemRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.ApproveWorkItemRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ApproveWorkItemRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut agent_id__ = None;
                let mut comment__ = None;
                let mut commit__ = None;
                let mut fields_patch__ = None;
                let mut transition_id__ = None;
                let mut subject_digest__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Comment => {
                            if comment__.is_some() {
                                return Err(serde::de::Error::duplicate_field("comment"));
                            }
                            comment__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Commit => {
                            if commit__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commit"));
                            }
                            commit__ = map_.next_value()?;
                        }
                        GeneratedField::FieldsPatch => {
                            if fields_patch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fieldsPatch"));
                            }
                            fields_patch__ = map_.next_value()?;
                        }
                        GeneratedField::TransitionId => {
                            if transition_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("transitionId"));
                            }
                            transition_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SubjectDigest => {
                            if subject_digest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("subjectDigest"));
                            }
                            subject_digest__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ApproveWorkItemRequest {
                    agent_id: agent_id__.unwrap_or_default(),
                    comment: comment__.unwrap_or_default(),
                    commit: commit__,
                    fields_patch: fields_patch__,
                    transition_id: transition_id__.unwrap_or_default(),
                    subject_digest: subject_digest__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.ApproveWorkItemRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateHoldRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.target_kind.is_empty() {
            len += 1;
        }
        if !self.target_id.is_empty() {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        if self.actor.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.CreateHoldRequest", len)?;
        if !self.target_kind.is_empty() {
            struct_ser.serialize_field("target_kind", &self.target_kind)?;
        }
        if !self.target_id.is_empty() {
            struct_ser.serialize_field("target_id", &self.target_id)?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        if let Some(v) = self.actor.as_ref() {
            struct_ser.serialize_field("actor", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateHoldRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "target_kind",
            "targetKind",
            "target_id",
            "targetId",
            "reason",
            "actor",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            TargetKind,
            TargetId,
            Reason,
            Actor,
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
                            "targetKind" | "target_kind" => Ok(GeneratedField::TargetKind),
                            "targetId" | "target_id" => Ok(GeneratedField::TargetId),
                            "reason" => Ok(GeneratedField::Reason),
                            "actor" => Ok(GeneratedField::Actor),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateHoldRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.CreateHoldRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateHoldRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut target_kind__ = None;
                let mut target_id__ = None;
                let mut reason__ = None;
                let mut actor__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::TargetKind => {
                            if target_kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("targetKind"));
                            }
                            target_kind__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TargetId => {
                            if target_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("targetId"));
                            }
                            target_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Actor => {
                            if actor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actor"));
                            }
                            actor__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateHoldRequest {
                    target_kind: target_kind__.unwrap_or_default(),
                    target_id: target_id__.unwrap_or_default(),
                    reason: reason__.unwrap_or_default(),
                    actor: actor__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.CreateHoldRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for GetMyPreferencesResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.preferences.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.GetMyPreferencesResponse", len)?;
        if let Some(v) = self.preferences.as_ref() {
            struct_ser.serialize_field("preferences", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for GetMyPreferencesResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "preferences",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Preferences,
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
                            "preferences" => Ok(GeneratedField::Preferences),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = GetMyPreferencesResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.GetMyPreferencesResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<GetMyPreferencesResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut preferences__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Preferences => {
                            if preferences__.is_some() {
                                return Err(serde::de::Error::duplicate_field("preferences"));
                            }
                            preferences__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(GetMyPreferencesResponse {
                    preferences: preferences__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.GetMyPreferencesResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Hold {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.hold_id.is_empty() {
            len += 1;
        }
        if self.generation != 0 {
            len += 1;
        }
        if self.target.is_some() {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if self.actor.is_some() {
            len += 1;
        }
        if self.delegate.is_some() {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        if self.attempt.is_some() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        if self.released_at.is_some() {
            len += 1;
        }
        if self.released_by.is_some() {
            len += 1;
        }
        if self.released_delegate.is_some() {
            len += 1;
        }
        if self.runner.is_some() {
            len += 1;
        }
        if self.vm.is_some() {
            len += 1;
        }
        if !self.origin.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.Hold", len)?;
        if !self.hold_id.is_empty() {
            struct_ser.serialize_field("hold_id", &self.hold_id)?;
        }
        if self.generation != 0 {
            struct_ser.serialize_field("generation", &self.generation)?;
        }
        if let Some(v) = self.target.as_ref() {
            struct_ser.serialize_field("target", v)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if let Some(v) = self.actor.as_ref() {
            struct_ser.serialize_field("actor", v)?;
        }
        if let Some(v) = self.delegate.as_ref() {
            struct_ser.serialize_field("delegate", v)?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        if let Some(v) = self.attempt.as_ref() {
            struct_ser.serialize_field("attempt", v)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        if let Some(v) = self.released_at.as_ref() {
            struct_ser.serialize_field("released_at", v)?;
        }
        if let Some(v) = self.released_by.as_ref() {
            struct_ser.serialize_field("released_by", v)?;
        }
        if let Some(v) = self.released_delegate.as_ref() {
            struct_ser.serialize_field("released_delegate", v)?;
        }
        if let Some(v) = self.runner.as_ref() {
            struct_ser.serialize_field("runner", v)?;
        }
        if let Some(v) = self.vm.as_ref() {
            struct_ser.serialize_field("vm", v)?;
        }
        if !self.origin.is_empty() {
            struct_ser.serialize_field("origin", &self.origin)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Hold {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "hold_id",
            "holdId",
            "generation",
            "target",
            "state",
            "actor",
            "delegate",
            "reason",
            "attempt",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
            "released_at",
            "releasedAt",
            "released_by",
            "releasedBy",
            "released_delegate",
            "releasedDelegate",
            "runner",
            "vm",
            "origin",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            HoldId,
            Generation,
            Target,
            State,
            Actor,
            Delegate,
            Reason,
            Attempt,
            CreatedAt,
            UpdatedAt,
            ReleasedAt,
            ReleasedBy,
            ReleasedDelegate,
            Runner,
            Vm,
            Origin,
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
                            "holdId" | "hold_id" => Ok(GeneratedField::HoldId),
                            "generation" => Ok(GeneratedField::Generation),
                            "target" => Ok(GeneratedField::Target),
                            "state" => Ok(GeneratedField::State),
                            "actor" => Ok(GeneratedField::Actor),
                            "delegate" => Ok(GeneratedField::Delegate),
                            "reason" => Ok(GeneratedField::Reason),
                            "attempt" => Ok(GeneratedField::Attempt),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            "releasedAt" | "released_at" => Ok(GeneratedField::ReleasedAt),
                            "releasedBy" | "released_by" => Ok(GeneratedField::ReleasedBy),
                            "releasedDelegate" | "released_delegate" => Ok(GeneratedField::ReleasedDelegate),
                            "runner" => Ok(GeneratedField::Runner),
                            "vm" => Ok(GeneratedField::Vm),
                            "origin" => Ok(GeneratedField::Origin),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Hold;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.Hold")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Hold, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut hold_id__ = None;
                let mut generation__ = None;
                let mut target__ = None;
                let mut state__ = None;
                let mut actor__ = None;
                let mut delegate__ = None;
                let mut reason__ = None;
                let mut attempt__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                let mut released_at__ = None;
                let mut released_by__ = None;
                let mut released_delegate__ = None;
                let mut runner__ = None;
                let mut vm__ = None;
                let mut origin__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::HoldId => {
                            if hold_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("holdId"));
                            }
                            hold_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Generation => {
                            if generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("generation"));
                            }
                            generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Target => {
                            if target__.is_some() {
                                return Err(serde::de::Error::duplicate_field("target"));
                            }
                            target__ = map_.next_value()?;
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Actor => {
                            if actor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actor"));
                            }
                            actor__ = map_.next_value()?;
                        }
                        GeneratedField::Delegate => {
                            if delegate__.is_some() {
                                return Err(serde::de::Error::duplicate_field("delegate"));
                            }
                            delegate__ = map_.next_value()?;
                        }
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Attempt => {
                            if attempt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attempt"));
                            }
                            attempt__ = map_.next_value()?;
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
                        GeneratedField::ReleasedAt => {
                            if released_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("releasedAt"));
                            }
                            released_at__ = map_.next_value()?;
                        }
                        GeneratedField::ReleasedBy => {
                            if released_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("releasedBy"));
                            }
                            released_by__ = map_.next_value()?;
                        }
                        GeneratedField::ReleasedDelegate => {
                            if released_delegate__.is_some() {
                                return Err(serde::de::Error::duplicate_field("releasedDelegate"));
                            }
                            released_delegate__ = map_.next_value()?;
                        }
                        GeneratedField::Runner => {
                            if runner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runner"));
                            }
                            runner__ = map_.next_value()?;
                        }
                        GeneratedField::Vm => {
                            if vm__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vm"));
                            }
                            vm__ = map_.next_value()?;
                        }
                        GeneratedField::Origin => {
                            if origin__.is_some() {
                                return Err(serde::de::Error::duplicate_field("origin"));
                            }
                            origin__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Hold {
                    hold_id: hold_id__.unwrap_or_default(),
                    generation: generation__.unwrap_or_default(),
                    target: target__,
                    state: state__.unwrap_or_default(),
                    actor: actor__,
                    delegate: delegate__,
                    reason: reason__.unwrap_or_default(),
                    attempt: attempt__,
                    created_at: created_at__,
                    updated_at: updated_at__,
                    released_at: released_at__,
                    released_by: released_by__,
                    released_delegate: released_delegate__,
                    runner: runner__,
                    vm: vm__,
                    origin: origin__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.Hold", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for HoldConflict {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.code.is_empty() {
            len += 1;
        }
        if self.hold.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.HoldConflict", len)?;
        if !self.code.is_empty() {
            struct_ser.serialize_field("code", &self.code)?;
        }
        if let Some(v) = self.hold.as_ref() {
            struct_ser.serialize_field("hold", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for HoldConflict {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "code",
            "hold",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Code,
            Hold,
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
                            "hold" => Ok(GeneratedField::Hold),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = HoldConflict;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.HoldConflict")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<HoldConflict, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut code__ = None;
                let mut hold__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Code => {
                            if code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("code"));
                            }
                            code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Hold => {
                            if hold__.is_some() {
                                return Err(serde::de::Error::duplicate_field("hold"));
                            }
                            hold__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(HoldConflict {
                    code: code__.unwrap_or_default(),
                    hold: hold__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.HoldConflict", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for HoldDelivery {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.status.is_empty() {
            len += 1;
        }
        if !self.detail.is_empty() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        if self.vm_hold_generation.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.HoldDelivery", len)?;
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if !self.detail.is_empty() {
            struct_ser.serialize_field("detail", &self.detail)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        if let Some(v) = self.vm_hold_generation.as_ref() {
            struct_ser.serialize_field("vm_hold_generation", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for HoldDelivery {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "status",
            "detail",
            "updated_at",
            "updatedAt",
            "vm_hold_generation",
            "vmHoldGeneration",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Status,
            Detail,
            UpdatedAt,
            VmHoldGeneration,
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
                            "status" => Ok(GeneratedField::Status),
                            "detail" => Ok(GeneratedField::Detail),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            "vmHoldGeneration" | "vm_hold_generation" => Ok(GeneratedField::VmHoldGeneration),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = HoldDelivery;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.HoldDelivery")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<HoldDelivery, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut status__ = None;
                let mut detail__ = None;
                let mut updated_at__ = None;
                let mut vm_hold_generation__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Detail => {
                            if detail__.is_some() {
                                return Err(serde::de::Error::duplicate_field("detail"));
                            }
                            detail__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UpdatedAt => {
                            if updated_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updatedAt"));
                            }
                            updated_at__ = map_.next_value()?;
                        }
                        GeneratedField::VmHoldGeneration => {
                            if vm_hold_generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vmHoldGeneration"));
                            }
                            vm_hold_generation__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(HoldDelivery {
                    status: status__.unwrap_or_default(),
                    detail: detail__.unwrap_or_default(),
                    updated_at: updated_at__,
                    vm_hold_generation: vm_hold_generation__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.HoldDelivery", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for HoldEvent {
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
        if self.hold.is_some() {
            len += 1;
        }
        if !self.previous_state.is_empty() {
            len += 1;
        }
        if self.timestamp.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.HoldEvent", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if let Some(v) = self.hold.as_ref() {
            struct_ser.serialize_field("hold", v)?;
        }
        if !self.previous_state.is_empty() {
            struct_ser.serialize_field("previous_state", &self.previous_state)?;
        }
        if let Some(v) = self.timestamp.as_ref() {
            struct_ser.serialize_field("timestamp", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for HoldEvent {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "hold",
            "previous_state",
            "previousState",
            "timestamp",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            Hold,
            PreviousState,
            Timestamp,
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
                            "hold" => Ok(GeneratedField::Hold),
                            "previousState" | "previous_state" => Ok(GeneratedField::PreviousState),
                            "timestamp" => Ok(GeneratedField::Timestamp),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = HoldEvent;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.HoldEvent")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<HoldEvent, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut hold__ = None;
                let mut previous_state__ = None;
                let mut timestamp__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::Hold => {
                            if hold__.is_some() {
                                return Err(serde::de::Error::duplicate_field("hold"));
                            }
                            hold__ = map_.next_value()?;
                        }
                        GeneratedField::PreviousState => {
                            if previous_state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("previousState"));
                            }
                            previous_state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Timestamp => {
                            if timestamp__.is_some() {
                                return Err(serde::de::Error::duplicate_field("timestamp"));
                            }
                            timestamp__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(HoldEvent {
                    meta: meta__,
                    hold: hold__,
                    previous_state: previous_state__.unwrap_or_default(),
                    timestamp: timestamp__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.HoldEvent", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for HoldTarget {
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
        if !self.id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.HoldTarget", len)?;
        if !self.kind.is_empty() {
            struct_ser.serialize_field("kind", &self.kind)?;
        }
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for HoldTarget {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "kind",
            "id",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Kind,
            Id,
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
                            "id" => Ok(GeneratedField::Id),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = HoldTarget;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.HoldTarget")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<HoldTarget, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut kind__ = None;
                let mut id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Kind => {
                            if kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kind"));
                            }
                            kind__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(HoldTarget {
                    kind: kind__.unwrap_or_default(),
                    id: id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.HoldTarget", FIELDS, GeneratedVisitor)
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
impl serde::Serialize for ListSchedulesResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.schedules.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.ListSchedulesResponse", len)?;
        if !self.schedules.is_empty() {
            struct_ser.serialize_field("schedules", &self.schedules)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListSchedulesResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "schedules",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Schedules,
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
                            "schedules" => Ok(GeneratedField::Schedules),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListSchedulesResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.ListSchedulesResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListSchedulesResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut schedules__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Schedules => {
                            if schedules__.is_some() {
                                return Err(serde::de::Error::duplicate_field("schedules"));
                            }
                            schedules__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListSchedulesResponse {
                    schedules: schedules__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.ListSchedulesResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListWorkItemAttachmentsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.attachments.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.ListWorkItemAttachmentsResponse", len)?;
        if !self.attachments.is_empty() {
            struct_ser.serialize_field("attachments", &self.attachments)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListWorkItemAttachmentsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "attachments",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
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
            type Value = ListWorkItemAttachmentsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.ListWorkItemAttachmentsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListWorkItemAttachmentsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut attachments__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Attachments => {
                            if attachments__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attachments"));
                            }
                            attachments__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListWorkItemAttachmentsResponse {
                    attachments: attachments__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.ListWorkItemAttachmentsResponse", FIELDS, GeneratedVisitor)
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
impl serde::Serialize for NotificationBadge {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.r#type.is_empty() {
            len += 1;
        }
        if self.count.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.NotificationBadge", len)?;
        if !self.r#type.is_empty() {
            struct_ser.serialize_field("type", &self.r#type)?;
        }
        if let Some(v) = self.count.as_ref() {
            struct_ser.serialize_field("count", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for NotificationBadge {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "type",
            "count",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Type,
            Count,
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
                            "type" => Ok(GeneratedField::Type),
                            "count" => Ok(GeneratedField::Count),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = NotificationBadge;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.NotificationBadge")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<NotificationBadge, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut r#type__ = None;
                let mut count__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Type => {
                            if r#type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("type"));
                            }
                            r#type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Count => {
                            if count__.is_some() {
                                return Err(serde::de::Error::duplicate_field("count"));
                            }
                            count__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(NotificationBadge {
                    r#type: r#type__.unwrap_or_default(),
                    count: count__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.NotificationBadge", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for NotificationKeepalive {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.r#type.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.NotificationKeepalive", len)?;
        if !self.r#type.is_empty() {
            struct_ser.serialize_field("type", &self.r#type)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for NotificationKeepalive {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "type",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Type,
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
                            "type" => Ok(GeneratedField::Type),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = NotificationKeepalive;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.NotificationKeepalive")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<NotificationKeepalive, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut r#type__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Type => {
                            if r#type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("type"));
                            }
                            r#type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(NotificationKeepalive {
                    r#type: r#type__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.NotificationKeepalive", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RejectWorkItemRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.agent_id.is_empty() {
            len += 1;
        }
        if !self.comment.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.RejectWorkItemRequest", len)?;
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.comment.is_empty() {
            struct_ser.serialize_field("comment", &self.comment)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RejectWorkItemRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "agent_id",
            "agentId",
            "comment",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AgentId,
            Comment,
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
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "comment" => Ok(GeneratedField::Comment),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RejectWorkItemRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.RejectWorkItemRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RejectWorkItemRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut agent_id__ = None;
                let mut comment__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Comment => {
                            if comment__.is_some() {
                                return Err(serde::de::Error::duplicate_field("comment"));
                            }
                            comment__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RejectWorkItemRequest {
                    agent_id: agent_id__.unwrap_or_default(),
                    comment: comment__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.RejectWorkItemRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ReleaseHoldRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.generation != 0 {
            len += 1;
        }
        if self.actor.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.ReleaseHoldRequest", len)?;
        if self.generation != 0 {
            struct_ser.serialize_field("generation", &self.generation)?;
        }
        if let Some(v) = self.actor.as_ref() {
            struct_ser.serialize_field("actor", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ReleaseHoldRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "generation",
            "actor",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Generation,
            Actor,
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
                            "generation" => Ok(GeneratedField::Generation),
                            "actor" => Ok(GeneratedField::Actor),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ReleaseHoldRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.ReleaseHoldRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ReleaseHoldRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut generation__ = None;
                let mut actor__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Generation => {
                            if generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("generation"));
                            }
                            generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Actor => {
                            if actor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actor"));
                            }
                            actor__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ReleaseHoldRequest {
                    generation: generation__.unwrap_or_default(),
                    actor: actor__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.ReleaseHoldRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RuntimeAgentDrive {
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
        if self.read_only {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.RuntimeAgentDrive", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if self.read_only {
            struct_ser.serialize_field("read_only", &self.read_only)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RuntimeAgentDrive {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "read_only",
            "readOnly",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            ReadOnly,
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
                            "readOnly" | "read_only" => Ok(GeneratedField::ReadOnly),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RuntimeAgentDrive;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.RuntimeAgentDrive")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RuntimeAgentDrive, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut read_only__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ReadOnly => {
                            if read_only__.is_some() {
                                return Err(serde::de::Error::duplicate_field("readOnly"));
                            }
                            read_only__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RuntimeAgentDrive {
                    id: id__.unwrap_or_default(),
                    read_only: read_only__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.RuntimeAgentDrive", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RuntimeAgentResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.status.is_empty() {
            len += 1;
        }
        if !self.agent_id.is_empty() {
            len += 1;
        }
        if !self.container_id.is_empty() {
            len += 1;
        }
        if self.retry_after_seconds != 0 {
            len += 1;
        }
        if !self.error.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.RuntimeAgentResponse", len)?;
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.container_id.is_empty() {
            struct_ser.serialize_field("container_id", &self.container_id)?;
        }
        if self.retry_after_seconds != 0 {
            struct_ser.serialize_field("retry_after_seconds", &self.retry_after_seconds)?;
        }
        if !self.error.is_empty() {
            struct_ser.serialize_field("error", &self.error)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RuntimeAgentResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "status",
            "agent_id",
            "agentId",
            "container_id",
            "containerId",
            "retry_after_seconds",
            "retryAfterSeconds",
            "error",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Status,
            AgentId,
            ContainerId,
            RetryAfterSeconds,
            Error,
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
                            "status" => Ok(GeneratedField::Status),
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "containerId" | "container_id" => Ok(GeneratedField::ContainerId),
                            "retryAfterSeconds" | "retry_after_seconds" => Ok(GeneratedField::RetryAfterSeconds),
                            "error" => Ok(GeneratedField::Error),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RuntimeAgentResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.RuntimeAgentResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RuntimeAgentResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut status__ = None;
                let mut agent_id__ = None;
                let mut container_id__ = None;
                let mut retry_after_seconds__ = None;
                let mut error__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ContainerId => {
                            if container_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("containerId"));
                            }
                            container_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RetryAfterSeconds => {
                            if retry_after_seconds__.is_some() {
                                return Err(serde::de::Error::duplicate_field("retryAfterSeconds"));
                            }
                            retry_after_seconds__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Error => {
                            if error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("error"));
                            }
                            error__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RuntimeAgentResponse {
                    status: status__.unwrap_or_default(),
                    agent_id: agent_id__.unwrap_or_default(),
                    container_id: container_id__.unwrap_or_default(),
                    retry_after_seconds: retry_after_seconds__.unwrap_or_default(),
                    error: error__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.RuntimeAgentResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RuntimeAgentSpec {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.node_url.is_empty() {
            len += 1;
        }
        if !self.node_id.is_empty() {
            len += 1;
        }
        if !self.vm_name.is_empty() {
            len += 1;
        }
        if !self.state_drive.is_empty() {
            len += 1;
        }
        if !self.secrets_drive.is_empty() {
            len += 1;
        }
        if self.secrets_drive_read_only {
            len += 1;
        }
        if !self.drives.is_empty() {
            len += 1;
        }
        if !self.shares.is_empty() {
            len += 1;
        }
        if !self.network_id.is_empty() {
            len += 1;
        }
        if self.cores != 0 {
            len += 1;
        }
        if self.memory_gib != 0 {
            len += 1;
        }
        if !self.root_size.is_empty() {
            len += 1;
        }
        if !self.tags.is_empty() {
            len += 1;
        }
        if !self.runs_as.is_empty() {
            len += 1;
        }
        if !self.env.is_empty() {
            len += 1;
        }
        if !self.restart_policy.is_empty() {
            len += 1;
        }
        if self.max_idle_minutes != 0 {
            len += 1;
        }
        if self.max_duration_minutes != 0 {
            len += 1;
        }
        if self.stopped_ttl_sec != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.RuntimeAgentSpec", len)?;
        if !self.node_url.is_empty() {
            struct_ser.serialize_field("node_url", &self.node_url)?;
        }
        if !self.node_id.is_empty() {
            struct_ser.serialize_field("node_id", &self.node_id)?;
        }
        if !self.vm_name.is_empty() {
            struct_ser.serialize_field("vm_name", &self.vm_name)?;
        }
        if !self.state_drive.is_empty() {
            struct_ser.serialize_field("state_drive", &self.state_drive)?;
        }
        if !self.secrets_drive.is_empty() {
            struct_ser.serialize_field("secrets_drive", &self.secrets_drive)?;
        }
        if self.secrets_drive_read_only {
            struct_ser.serialize_field("secrets_drive_read_only", &self.secrets_drive_read_only)?;
        }
        if !self.drives.is_empty() {
            struct_ser.serialize_field("drives", &self.drives)?;
        }
        if !self.shares.is_empty() {
            struct_ser.serialize_field("shares", &self.shares)?;
        }
        if !self.network_id.is_empty() {
            struct_ser.serialize_field("network_id", &self.network_id)?;
        }
        if self.cores != 0 {
            struct_ser.serialize_field("cores", &self.cores)?;
        }
        if self.memory_gib != 0 {
            struct_ser.serialize_field("memory_gib", &self.memory_gib)?;
        }
        if !self.root_size.is_empty() {
            struct_ser.serialize_field("root_size", &self.root_size)?;
        }
        if !self.tags.is_empty() {
            struct_ser.serialize_field("tags", &self.tags)?;
        }
        if !self.runs_as.is_empty() {
            struct_ser.serialize_field("runs_as", &self.runs_as)?;
        }
        if !self.env.is_empty() {
            struct_ser.serialize_field("env", &self.env)?;
        }
        if !self.restart_policy.is_empty() {
            struct_ser.serialize_field("restart_policy", &self.restart_policy)?;
        }
        if self.max_idle_minutes != 0 {
            struct_ser.serialize_field("max_idle_minutes", &self.max_idle_minutes)?;
        }
        if self.max_duration_minutes != 0 {
            struct_ser.serialize_field("max_duration_minutes", &self.max_duration_minutes)?;
        }
        if self.stopped_ttl_sec != 0 {
            struct_ser.serialize_field("stopped_ttl_sec", &self.stopped_ttl_sec)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RuntimeAgentSpec {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "node_url",
            "nodeUrl",
            "node_id",
            "nodeId",
            "vm_name",
            "vmName",
            "state_drive",
            "stateDrive",
            "secrets_drive",
            "secretsDrive",
            "secrets_drive_read_only",
            "secretsDriveReadOnly",
            "drives",
            "shares",
            "network_id",
            "networkId",
            "cores",
            "memory_gib",
            "memoryGib",
            "root_size",
            "rootSize",
            "tags",
            "runs_as",
            "runsAs",
            "env",
            "restart_policy",
            "restartPolicy",
            "max_idle_minutes",
            "maxIdleMinutes",
            "max_duration_minutes",
            "maxDurationMinutes",
            "stopped_ttl_sec",
            "stoppedTtlSec",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            NodeUrl,
            NodeId,
            VmName,
            StateDrive,
            SecretsDrive,
            SecretsDriveReadOnly,
            Drives,
            Shares,
            NetworkId,
            Cores,
            MemoryGib,
            RootSize,
            Tags,
            RunsAs,
            Env,
            RestartPolicy,
            MaxIdleMinutes,
            MaxDurationMinutes,
            StoppedTtlSec,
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
                            "nodeUrl" | "node_url" => Ok(GeneratedField::NodeUrl),
                            "nodeId" | "node_id" => Ok(GeneratedField::NodeId),
                            "vmName" | "vm_name" => Ok(GeneratedField::VmName),
                            "stateDrive" | "state_drive" => Ok(GeneratedField::StateDrive),
                            "secretsDrive" | "secrets_drive" => Ok(GeneratedField::SecretsDrive),
                            "secretsDriveReadOnly" | "secrets_drive_read_only" => Ok(GeneratedField::SecretsDriveReadOnly),
                            "drives" => Ok(GeneratedField::Drives),
                            "shares" => Ok(GeneratedField::Shares),
                            "networkId" | "network_id" => Ok(GeneratedField::NetworkId),
                            "cores" => Ok(GeneratedField::Cores),
                            "memoryGib" | "memory_gib" => Ok(GeneratedField::MemoryGib),
                            "rootSize" | "root_size" => Ok(GeneratedField::RootSize),
                            "tags" => Ok(GeneratedField::Tags),
                            "runsAs" | "runs_as" => Ok(GeneratedField::RunsAs),
                            "env" => Ok(GeneratedField::Env),
                            "restartPolicy" | "restart_policy" => Ok(GeneratedField::RestartPolicy),
                            "maxIdleMinutes" | "max_idle_minutes" => Ok(GeneratedField::MaxIdleMinutes),
                            "maxDurationMinutes" | "max_duration_minutes" => Ok(GeneratedField::MaxDurationMinutes),
                            "stoppedTtlSec" | "stopped_ttl_sec" => Ok(GeneratedField::StoppedTtlSec),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RuntimeAgentSpec;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.RuntimeAgentSpec")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RuntimeAgentSpec, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut node_url__ = None;
                let mut node_id__ = None;
                let mut vm_name__ = None;
                let mut state_drive__ = None;
                let mut secrets_drive__ = None;
                let mut secrets_drive_read_only__ = None;
                let mut drives__ = None;
                let mut shares__ = None;
                let mut network_id__ = None;
                let mut cores__ = None;
                let mut memory_gib__ = None;
                let mut root_size__ = None;
                let mut tags__ = None;
                let mut runs_as__ = None;
                let mut env__ = None;
                let mut restart_policy__ = None;
                let mut max_idle_minutes__ = None;
                let mut max_duration_minutes__ = None;
                let mut stopped_ttl_sec__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::NodeUrl => {
                            if node_url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nodeUrl"));
                            }
                            node_url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NodeId => {
                            if node_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nodeId"));
                            }
                            node_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::VmName => {
                            if vm_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vmName"));
                            }
                            vm_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StateDrive => {
                            if state_drive__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stateDrive"));
                            }
                            state_drive__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SecretsDrive => {
                            if secrets_drive__.is_some() {
                                return Err(serde::de::Error::duplicate_field("secretsDrive"));
                            }
                            secrets_drive__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SecretsDriveReadOnly => {
                            if secrets_drive_read_only__.is_some() {
                                return Err(serde::de::Error::duplicate_field("secretsDriveReadOnly"));
                            }
                            secrets_drive_read_only__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Drives => {
                            if drives__.is_some() {
                                return Err(serde::de::Error::duplicate_field("drives"));
                            }
                            drives__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Shares => {
                            if shares__.is_some() {
                                return Err(serde::de::Error::duplicate_field("shares"));
                            }
                            shares__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NetworkId => {
                            if network_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("networkId"));
                            }
                            network_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Cores => {
                            if cores__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cores"));
                            }
                            cores__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::MemoryGib => {
                            if memory_gib__.is_some() {
                                return Err(serde::de::Error::duplicate_field("memoryGib"));
                            }
                            memory_gib__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::RootSize => {
                            if root_size__.is_some() {
                                return Err(serde::de::Error::duplicate_field("rootSize"));
                            }
                            root_size__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tags => {
                            if tags__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tags"));
                            }
                            tags__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RunsAs => {
                            if runs_as__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runsAs"));
                            }
                            runs_as__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Env => {
                            if env__.is_some() {
                                return Err(serde::de::Error::duplicate_field("env"));
                            }
                            env__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::RestartPolicy => {
                            if restart_policy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("restartPolicy"));
                            }
                            restart_policy__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MaxIdleMinutes => {
                            if max_idle_minutes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxIdleMinutes"));
                            }
                            max_idle_minutes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::MaxDurationMinutes => {
                            if max_duration_minutes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxDurationMinutes"));
                            }
                            max_duration_minutes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::StoppedTtlSec => {
                            if stopped_ttl_sec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stoppedTtlSec"));
                            }
                            stopped_ttl_sec__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RuntimeAgentSpec {
                    node_url: node_url__.unwrap_or_default(),
                    node_id: node_id__.unwrap_or_default(),
                    vm_name: vm_name__.unwrap_or_default(),
                    state_drive: state_drive__.unwrap_or_default(),
                    secrets_drive: secrets_drive__.unwrap_or_default(),
                    secrets_drive_read_only: secrets_drive_read_only__.unwrap_or_default(),
                    drives: drives__.unwrap_or_default(),
                    shares: shares__.unwrap_or_default(),
                    network_id: network_id__.unwrap_or_default(),
                    cores: cores__.unwrap_or_default(),
                    memory_gib: memory_gib__.unwrap_or_default(),
                    root_size: root_size__.unwrap_or_default(),
                    tags: tags__.unwrap_or_default(),
                    runs_as: runs_as__.unwrap_or_default(),
                    env: env__.unwrap_or_default(),
                    restart_policy: restart_policy__.unwrap_or_default(),
                    max_idle_minutes: max_idle_minutes__.unwrap_or_default(),
                    max_duration_minutes: max_duration_minutes__.unwrap_or_default(),
                    stopped_ttl_sec: stopped_ttl_sec__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.RuntimeAgentSpec", FIELDS, GeneratedVisitor)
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
impl serde::Serialize for SearchWorkItemsRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.q.is_empty() {
            len += 1;
        }
        if self.limit != 0 {
            len += 1;
        }
        if self.offset != 0 {
            len += 1;
        }
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.instance_id.is_empty() {
            len += 1;
        }
        if !self.template_id.is_empty() {
            len += 1;
        }
        if !self.assignee.is_empty() {
            len += 1;
        }
        if self.needs_my_action {
            len += 1;
        }
        if !self.action_kind.is_empty() {
            len += 1;
        }
        if !self.priority.is_empty() {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if !self.step_type.is_empty() {
            len += 1;
        }
        if !self.step_id.is_empty() {
            len += 1;
        }
        if !self.sort.is_empty() {
            len += 1;
        }
        if !self.pr_repo.is_empty() {
            len += 1;
        }
        if !self.pr_number.is_empty() {
            len += 1;
        }
        if self.has_pr {
            len += 1;
        }
        if !self.subject_kind.is_empty() {
            len += 1;
        }
        if !self.subject_action.is_empty() {
            len += 1;
        }
        if !self.include.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.SearchWorkItemsRequest", len)?;
        if !self.q.is_empty() {
            struct_ser.serialize_field("q", &self.q)?;
        }
        if self.limit != 0 {
            struct_ser.serialize_field("limit", &self.limit)?;
        }
        if self.offset != 0 {
            struct_ser.serialize_field("offset", &self.offset)?;
        }
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.instance_id.is_empty() {
            struct_ser.serialize_field("instance_id", &self.instance_id)?;
        }
        if !self.template_id.is_empty() {
            struct_ser.serialize_field("template_id", &self.template_id)?;
        }
        if !self.assignee.is_empty() {
            struct_ser.serialize_field("assignee", &self.assignee)?;
        }
        if self.needs_my_action {
            struct_ser.serialize_field("needs_my_action", &self.needs_my_action)?;
        }
        if !self.action_kind.is_empty() {
            struct_ser.serialize_field("action_kind", &self.action_kind)?;
        }
        if !self.priority.is_empty() {
            struct_ser.serialize_field("priority", &self.priority)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if !self.step_type.is_empty() {
            struct_ser.serialize_field("step_type", &self.step_type)?;
        }
        if !self.step_id.is_empty() {
            struct_ser.serialize_field("step_id", &self.step_id)?;
        }
        if !self.sort.is_empty() {
            struct_ser.serialize_field("sort", &self.sort)?;
        }
        if !self.pr_repo.is_empty() {
            struct_ser.serialize_field("pr_repo", &self.pr_repo)?;
        }
        if !self.pr_number.is_empty() {
            struct_ser.serialize_field("pr_number", &self.pr_number)?;
        }
        if self.has_pr {
            struct_ser.serialize_field("has_pr", &self.has_pr)?;
        }
        if !self.subject_kind.is_empty() {
            struct_ser.serialize_field("subject_kind", &self.subject_kind)?;
        }
        if !self.subject_action.is_empty() {
            struct_ser.serialize_field("subject_action", &self.subject_action)?;
        }
        if !self.include.is_empty() {
            struct_ser.serialize_field("include", &self.include)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SearchWorkItemsRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "q",
            "limit",
            "offset",
            "project_id",
            "projectId",
            "instance_id",
            "instanceId",
            "template_id",
            "templateId",
            "assignee",
            "needs_my_action",
            "needsMyAction",
            "action_kind",
            "actionKind",
            "priority",
            "state",
            "step_type",
            "stepType",
            "step_id",
            "stepId",
            "sort",
            "pr_repo",
            "prRepo",
            "pr_number",
            "prNumber",
            "has_pr",
            "hasPr",
            "subject_kind",
            "subjectKind",
            "subject_action",
            "subjectAction",
            "include",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Q,
            Limit,
            Offset,
            ProjectId,
            InstanceId,
            TemplateId,
            Assignee,
            NeedsMyAction,
            ActionKind,
            Priority,
            State,
            StepType,
            StepId,
            Sort,
            PrRepo,
            PrNumber,
            HasPr,
            SubjectKind,
            SubjectAction,
            Include,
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
                            "q" => Ok(GeneratedField::Q),
                            "limit" => Ok(GeneratedField::Limit),
                            "offset" => Ok(GeneratedField::Offset),
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "instanceId" | "instance_id" => Ok(GeneratedField::InstanceId),
                            "templateId" | "template_id" => Ok(GeneratedField::TemplateId),
                            "assignee" => Ok(GeneratedField::Assignee),
                            "needsMyAction" | "needs_my_action" => Ok(GeneratedField::NeedsMyAction),
                            "actionKind" | "action_kind" => Ok(GeneratedField::ActionKind),
                            "priority" => Ok(GeneratedField::Priority),
                            "state" => Ok(GeneratedField::State),
                            "stepType" | "step_type" => Ok(GeneratedField::StepType),
                            "stepId" | "step_id" => Ok(GeneratedField::StepId),
                            "sort" => Ok(GeneratedField::Sort),
                            "prRepo" | "pr_repo" => Ok(GeneratedField::PrRepo),
                            "prNumber" | "pr_number" => Ok(GeneratedField::PrNumber),
                            "hasPr" | "has_pr" => Ok(GeneratedField::HasPr),
                            "subjectKind" | "subject_kind" => Ok(GeneratedField::SubjectKind),
                            "subjectAction" | "subject_action" => Ok(GeneratedField::SubjectAction),
                            "include" => Ok(GeneratedField::Include),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SearchWorkItemsRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.SearchWorkItemsRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SearchWorkItemsRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut q__ = None;
                let mut limit__ = None;
                let mut offset__ = None;
                let mut project_id__ = None;
                let mut instance_id__ = None;
                let mut template_id__ = None;
                let mut assignee__ = None;
                let mut needs_my_action__ = None;
                let mut action_kind__ = None;
                let mut priority__ = None;
                let mut state__ = None;
                let mut step_type__ = None;
                let mut step_id__ = None;
                let mut sort__ = None;
                let mut pr_repo__ = None;
                let mut pr_number__ = None;
                let mut has_pr__ = None;
                let mut subject_kind__ = None;
                let mut subject_action__ = None;
                let mut include__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Q => {
                            if q__.is_some() {
                                return Err(serde::de::Error::duplicate_field("q"));
                            }
                            q__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Limit => {
                            if limit__.is_some() {
                                return Err(serde::de::Error::duplicate_field("limit"));
                            }
                            limit__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Offset => {
                            if offset__.is_some() {
                                return Err(serde::de::Error::duplicate_field("offset"));
                            }
                            offset__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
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
                        GeneratedField::TemplateId => {
                            if template_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("templateId"));
                            }
                            template_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Assignee => {
                            if assignee__.is_some() {
                                return Err(serde::de::Error::duplicate_field("assignee"));
                            }
                            assignee__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NeedsMyAction => {
                            if needs_my_action__.is_some() {
                                return Err(serde::de::Error::duplicate_field("needsMyAction"));
                            }
                            needs_my_action__ = Some(map_.next_value()?);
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
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StepType => {
                            if step_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stepType"));
                            }
                            step_type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StepId => {
                            if step_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stepId"));
                            }
                            step_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Sort => {
                            if sort__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sort"));
                            }
                            sort__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PrRepo => {
                            if pr_repo__.is_some() {
                                return Err(serde::de::Error::duplicate_field("prRepo"));
                            }
                            pr_repo__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PrNumber => {
                            if pr_number__.is_some() {
                                return Err(serde::de::Error::duplicate_field("prNumber"));
                            }
                            pr_number__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HasPr => {
                            if has_pr__.is_some() {
                                return Err(serde::de::Error::duplicate_field("hasPr"));
                            }
                            has_pr__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SubjectKind => {
                            if subject_kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("subjectKind"));
                            }
                            subject_kind__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SubjectAction => {
                            if subject_action__.is_some() {
                                return Err(serde::de::Error::duplicate_field("subjectAction"));
                            }
                            subject_action__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Include => {
                            if include__.is_some() {
                                return Err(serde::de::Error::duplicate_field("include"));
                            }
                            include__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SearchWorkItemsRequest {
                    q: q__.unwrap_or_default(),
                    limit: limit__.unwrap_or_default(),
                    offset: offset__.unwrap_or_default(),
                    project_id: project_id__.unwrap_or_default(),
                    instance_id: instance_id__.unwrap_or_default(),
                    template_id: template_id__.unwrap_or_default(),
                    assignee: assignee__.unwrap_or_default(),
                    needs_my_action: needs_my_action__.unwrap_or_default(),
                    action_kind: action_kind__.unwrap_or_default(),
                    priority: priority__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    step_type: step_type__.unwrap_or_default(),
                    step_id: step_id__.unwrap_or_default(),
                    sort: sort__.unwrap_or_default(),
                    pr_repo: pr_repo__.unwrap_or_default(),
                    pr_number: pr_number__.unwrap_or_default(),
                    has_pr: has_pr__.unwrap_or_default(),
                    subject_kind: subject_kind__.unwrap_or_default(),
                    subject_action: subject_action__.unwrap_or_default(),
                    include: include__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.SearchWorkItemsRequest", FIELDS, GeneratedVisitor)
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
impl serde::Serialize for StartRuntimeAgentRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.agent_id.is_empty() {
            len += 1;
        }
        if self.wake_spec.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.StartRuntimeAgentRequest", len)?;
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if let Some(v) = self.wake_spec.as_ref() {
            struct_ser.serialize_field("wake_spec", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StartRuntimeAgentRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "agent_id",
            "agentId",
            "wake_spec",
            "wakeSpec",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AgentId,
            WakeSpec,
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
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "wakeSpec" | "wake_spec" => Ok(GeneratedField::WakeSpec),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StartRuntimeAgentRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.StartRuntimeAgentRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StartRuntimeAgentRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut agent_id__ = None;
                let mut wake_spec__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::WakeSpec => {
                            if wake_spec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("wakeSpec"));
                            }
                            wake_spec__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(StartRuntimeAgentRequest {
                    agent_id: agent_id__.unwrap_or_default(),
                    wake_spec: wake_spec__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.StartRuntimeAgentRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StopRuntimeAgentRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.agent_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.StopRuntimeAgentRequest", len)?;
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StopRuntimeAgentRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "agent_id",
            "agentId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AgentId,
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
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StopRuntimeAgentRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.StopRuntimeAgentRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StopRuntimeAgentRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut agent_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(StopRuntimeAgentRequest {
                    agent_id: agent_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.StopRuntimeAgentRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UpdateMyPreferencesRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.preferences.is_some() {
            len += 1;
        }
        if self.clear_badge_due_within {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.UpdateMyPreferencesRequest", len)?;
        if let Some(v) = self.preferences.as_ref() {
            struct_ser.serialize_field("preferences", v)?;
        }
        if self.clear_badge_due_within {
            struct_ser.serialize_field("clear_badge_due_within", &self.clear_badge_due_within)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UpdateMyPreferencesRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "preferences",
            "clear_badge_due_within",
            "clearBadgeDueWithin",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Preferences,
            ClearBadgeDueWithin,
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
                            "preferences" => Ok(GeneratedField::Preferences),
                            "clearBadgeDueWithin" | "clear_badge_due_within" => Ok(GeneratedField::ClearBadgeDueWithin),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UpdateMyPreferencesRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.UpdateMyPreferencesRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UpdateMyPreferencesRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut preferences__ = None;
                let mut clear_badge_due_within__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Preferences => {
                            if preferences__.is_some() {
                                return Err(serde::de::Error::duplicate_field("preferences"));
                            }
                            preferences__ = map_.next_value()?;
                        }
                        GeneratedField::ClearBadgeDueWithin => {
                            if clear_badge_due_within__.is_some() {
                                return Err(serde::de::Error::duplicate_field("clearBadgeDueWithin"));
                            }
                            clear_badge_due_within__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UpdateMyPreferencesRequest {
                    preferences: preferences__,
                    clear_badge_due_within: clear_badge_due_within__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.UpdateMyPreferencesRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UpdateMyPreferencesResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.preferences.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.UpdateMyPreferencesResponse", len)?;
        if let Some(v) = self.preferences.as_ref() {
            struct_ser.serialize_field("preferences", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UpdateMyPreferencesResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "preferences",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Preferences,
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
                            "preferences" => Ok(GeneratedField::Preferences),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UpdateMyPreferencesResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.UpdateMyPreferencesResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UpdateMyPreferencesResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut preferences__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Preferences => {
                            if preferences__.is_some() {
                                return Err(serde::de::Error::duplicate_field("preferences"));
                            }
                            preferences__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UpdateMyPreferencesResponse {
                    preferences: preferences__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.UpdateMyPreferencesResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UserPreferences {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.badge_due_within.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.UserPreferences", len)?;
        if let Some(v) = self.badge_due_within.as_ref() {
            struct_ser.serialize_field("badge_due_within", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UserPreferences {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "badge_due_within",
            "badgeDueWithin",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            BadgeDueWithin,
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
                            "badgeDueWithin" | "badge_due_within" => Ok(GeneratedField::BadgeDueWithin),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UserPreferences;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.UserPreferences")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UserPreferences, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut badge_due_within__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::BadgeDueWithin => {
                            if badge_due_within__.is_some() {
                                return Err(serde::de::Error::duplicate_field("badgeDueWithin"));
                            }
                            badge_due_within__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UserPreferences {
                    badge_due_within: badge_due_within__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.UserPreferences", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WorkItem {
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
        if !self.title.is_empty() {
            len += 1;
        }
        if !self.description.is_empty() {
            len += 1;
        }
        if !self.current_step_id.is_empty() {
            len += 1;
        }
        if !self.assigned_agent_id.is_empty() {
            len += 1;
        }
        if !self.priority.is_empty() {
            len += 1;
        }
        if self.fields.is_some() {
            len += 1;
        }
        if !self.approved_commit.is_empty() {
            len += 1;
        }
        if !self.external_links.is_empty() {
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
        if !self.horizon.is_empty() {
            len += 1;
        }
        if self.sharkfin.is_some() {
            len += 1;
        }
        if self.can_write.is_some() {
            len += 1;
        }
        if self.can_comment.is_some() {
            len += 1;
        }
        if !self.blocked_by.is_empty() {
            len += 1;
        }
        if !self.warnings.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.WorkItem", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.instance_id.is_empty() {
            struct_ser.serialize_field("instance_id", &self.instance_id)?;
        }
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.description.is_empty() {
            struct_ser.serialize_field("description", &self.description)?;
        }
        if !self.current_step_id.is_empty() {
            struct_ser.serialize_field("current_step_id", &self.current_step_id)?;
        }
        if !self.assigned_agent_id.is_empty() {
            struct_ser.serialize_field("assigned_agent_id", &self.assigned_agent_id)?;
        }
        if !self.priority.is_empty() {
            struct_ser.serialize_field("priority", &self.priority)?;
        }
        if let Some(v) = self.fields.as_ref() {
            struct_ser.serialize_field("fields", v)?;
        }
        if !self.approved_commit.is_empty() {
            struct_ser.serialize_field("approved_commit", &self.approved_commit)?;
        }
        if !self.external_links.is_empty() {
            struct_ser.serialize_field("external_links", &self.external_links)?;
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
        if !self.horizon.is_empty() {
            struct_ser.serialize_field("horizon", &self.horizon)?;
        }
        if let Some(v) = self.sharkfin.as_ref() {
            struct_ser.serialize_field("sharkfin", v)?;
        }
        if let Some(v) = self.can_write.as_ref() {
            struct_ser.serialize_field("can_write", v)?;
        }
        if let Some(v) = self.can_comment.as_ref() {
            struct_ser.serialize_field("can_comment", v)?;
        }
        if !self.blocked_by.is_empty() {
            struct_ser.serialize_field("blocked_by", &self.blocked_by)?;
        }
        if !self.warnings.is_empty() {
            struct_ser.serialize_field("warnings", &self.warnings)?;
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
impl<'de> serde::Deserialize<'de> for WorkItem {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "instance_id",
            "instanceId",
            "title",
            "description",
            "current_step_id",
            "currentStepId",
            "assigned_agent_id",
            "assignedAgentId",
            "priority",
            "fields",
            "approved_commit",
            "approvedCommit",
            "external_links",
            "externalLinks",
            "milestone_id",
            "milestoneId",
            "bucket",
            "rank",
            "horizon",
            "sharkfin",
            "can_write",
            "canWrite",
            "can_comment",
            "canComment",
            "blocked_by",
            "blockedBy",
            "warnings",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            InstanceId,
            Title,
            Description,
            CurrentStepId,
            AssignedAgentId,
            Priority,
            Fields,
            ApprovedCommit,
            ExternalLinks,
            MilestoneId,
            Bucket,
            Rank,
            Horizon,
            Sharkfin,
            CanWrite,
            CanComment,
            BlockedBy,
            Warnings,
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
                            "instanceId" | "instance_id" => Ok(GeneratedField::InstanceId),
                            "title" => Ok(GeneratedField::Title),
                            "description" => Ok(GeneratedField::Description),
                            "currentStepId" | "current_step_id" => Ok(GeneratedField::CurrentStepId),
                            "assignedAgentId" | "assigned_agent_id" => Ok(GeneratedField::AssignedAgentId),
                            "priority" => Ok(GeneratedField::Priority),
                            "fields" => Ok(GeneratedField::Fields),
                            "approvedCommit" | "approved_commit" => Ok(GeneratedField::ApprovedCommit),
                            "externalLinks" | "external_links" => Ok(GeneratedField::ExternalLinks),
                            "milestoneId" | "milestone_id" => Ok(GeneratedField::MilestoneId),
                            "bucket" => Ok(GeneratedField::Bucket),
                            "rank" => Ok(GeneratedField::Rank),
                            "horizon" => Ok(GeneratedField::Horizon),
                            "sharkfin" => Ok(GeneratedField::Sharkfin),
                            "canWrite" | "can_write" => Ok(GeneratedField::CanWrite),
                            "canComment" | "can_comment" => Ok(GeneratedField::CanComment),
                            "blockedBy" | "blocked_by" => Ok(GeneratedField::BlockedBy),
                            "warnings" => Ok(GeneratedField::Warnings),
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
            type Value = WorkItem;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.WorkItem")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WorkItem, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut instance_id__ = None;
                let mut title__ = None;
                let mut description__ = None;
                let mut current_step_id__ = None;
                let mut assigned_agent_id__ = None;
                let mut priority__ = None;
                let mut fields__ = None;
                let mut approved_commit__ = None;
                let mut external_links__ = None;
                let mut milestone_id__ = None;
                let mut bucket__ = None;
                let mut rank__ = None;
                let mut horizon__ = None;
                let mut sharkfin__ = None;
                let mut can_write__ = None;
                let mut can_comment__ = None;
                let mut blocked_by__ = None;
                let mut warnings__ = None;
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
                        GeneratedField::InstanceId => {
                            if instance_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instanceId"));
                            }
                            instance_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Description => {
                            if description__.is_some() {
                                return Err(serde::de::Error::duplicate_field("description"));
                            }
                            description__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CurrentStepId => {
                            if current_step_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("currentStepId"));
                            }
                            current_step_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AssignedAgentId => {
                            if assigned_agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("assignedAgentId"));
                            }
                            assigned_agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Priority => {
                            if priority__.is_some() {
                                return Err(serde::de::Error::duplicate_field("priority"));
                            }
                            priority__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Fields => {
                            if fields__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fields"));
                            }
                            fields__ = map_.next_value()?;
                        }
                        GeneratedField::ApprovedCommit => {
                            if approved_commit__.is_some() {
                                return Err(serde::de::Error::duplicate_field("approvedCommit"));
                            }
                            approved_commit__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExternalLinks => {
                            if external_links__.is_some() {
                                return Err(serde::de::Error::duplicate_field("externalLinks"));
                            }
                            external_links__ = Some(map_.next_value()?);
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
                        GeneratedField::Horizon => {
                            if horizon__.is_some() {
                                return Err(serde::de::Error::duplicate_field("horizon"));
                            }
                            horizon__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Sharkfin => {
                            if sharkfin__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sharkfin"));
                            }
                            sharkfin__ = map_.next_value()?;
                        }
                        GeneratedField::CanWrite => {
                            if can_write__.is_some() {
                                return Err(serde::de::Error::duplicate_field("canWrite"));
                            }
                            can_write__ = map_.next_value()?;
                        }
                        GeneratedField::CanComment => {
                            if can_comment__.is_some() {
                                return Err(serde::de::Error::duplicate_field("canComment"));
                            }
                            can_comment__ = map_.next_value()?;
                        }
                        GeneratedField::BlockedBy => {
                            if blocked_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("blockedBy"));
                            }
                            blocked_by__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Warnings => {
                            if warnings__.is_some() {
                                return Err(serde::de::Error::duplicate_field("warnings"));
                            }
                            warnings__ = Some(map_.next_value()?);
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
                Ok(WorkItem {
                    id: id__.unwrap_or_default(),
                    instance_id: instance_id__.unwrap_or_default(),
                    title: title__.unwrap_or_default(),
                    description: description__.unwrap_or_default(),
                    current_step_id: current_step_id__.unwrap_or_default(),
                    assigned_agent_id: assigned_agent_id__.unwrap_or_default(),
                    priority: priority__.unwrap_or_default(),
                    fields: fields__,
                    approved_commit: approved_commit__.unwrap_or_default(),
                    external_links: external_links__.unwrap_or_default(),
                    milestone_id: milestone_id__.unwrap_or_default(),
                    bucket: bucket__.unwrap_or_default(),
                    rank: rank__.unwrap_or_default(),
                    horizon: horizon__.unwrap_or_default(),
                    sharkfin: sharkfin__,
                    can_write: can_write__,
                    can_comment: can_comment__,
                    blocked_by: blocked_by__.unwrap_or_default(),
                    warnings: warnings__.unwrap_or_default(),
                    created_at: created_at__,
                    updated_at: updated_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.WorkItem", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WorkItemAttachment {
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
        if !self.work_item_id.is_empty() {
            len += 1;
        }
        if !self.filename.is_empty() {
            len += 1;
        }
        if !self.content_type.is_empty() {
            len += 1;
        }
        if self.size_bytes != 0 {
            len += 1;
        }
        if !self.source.is_empty() {
            len += 1;
        }
        if !self.sharkfin_attachment_id.is_empty() {
            len += 1;
        }
        if !self.created_by.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if !self.url.is_empty() {
            len += 1;
        }
        if !self.download_url.is_empty() {
            len += 1;
        }
        if self.url_expires_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.WorkItemAttachment", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.work_item_id.is_empty() {
            struct_ser.serialize_field("work_item_id", &self.work_item_id)?;
        }
        if !self.filename.is_empty() {
            struct_ser.serialize_field("filename", &self.filename)?;
        }
        if !self.content_type.is_empty() {
            struct_ser.serialize_field("content_type", &self.content_type)?;
        }
        if self.size_bytes != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("size_bytes", ToString::to_string(&self.size_bytes).as_str())?;
        }
        if !self.source.is_empty() {
            struct_ser.serialize_field("source", &self.source)?;
        }
        if !self.sharkfin_attachment_id.is_empty() {
            struct_ser.serialize_field("sharkfin_attachment_id", &self.sharkfin_attachment_id)?;
        }
        if !self.created_by.is_empty() {
            struct_ser.serialize_field("created_by", &self.created_by)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if !self.url.is_empty() {
            struct_ser.serialize_field("url", &self.url)?;
        }
        if !self.download_url.is_empty() {
            struct_ser.serialize_field("download_url", &self.download_url)?;
        }
        if let Some(v) = self.url_expires_at.as_ref() {
            struct_ser.serialize_field("url_expires_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WorkItemAttachment {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "work_item_id",
            "workItemId",
            "filename",
            "content_type",
            "contentType",
            "size_bytes",
            "sizeBytes",
            "source",
            "sharkfin_attachment_id",
            "sharkfinAttachmentId",
            "created_by",
            "createdBy",
            "created_at",
            "createdAt",
            "url",
            "download_url",
            "downloadUrl",
            "url_expires_at",
            "urlExpiresAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            WorkItemId,
            Filename,
            ContentType,
            SizeBytes,
            Source,
            SharkfinAttachmentId,
            CreatedBy,
            CreatedAt,
            Url,
            DownloadUrl,
            UrlExpiresAt,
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
                            "workItemId" | "work_item_id" => Ok(GeneratedField::WorkItemId),
                            "filename" => Ok(GeneratedField::Filename),
                            "contentType" | "content_type" => Ok(GeneratedField::ContentType),
                            "sizeBytes" | "size_bytes" => Ok(GeneratedField::SizeBytes),
                            "source" => Ok(GeneratedField::Source),
                            "sharkfinAttachmentId" | "sharkfin_attachment_id" => Ok(GeneratedField::SharkfinAttachmentId),
                            "createdBy" | "created_by" => Ok(GeneratedField::CreatedBy),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "url" => Ok(GeneratedField::Url),
                            "downloadUrl" | "download_url" => Ok(GeneratedField::DownloadUrl),
                            "urlExpiresAt" | "url_expires_at" => Ok(GeneratedField::UrlExpiresAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WorkItemAttachment;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.WorkItemAttachment")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WorkItemAttachment, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut work_item_id__ = None;
                let mut filename__ = None;
                let mut content_type__ = None;
                let mut size_bytes__ = None;
                let mut source__ = None;
                let mut sharkfin_attachment_id__ = None;
                let mut created_by__ = None;
                let mut created_at__ = None;
                let mut url__ = None;
                let mut download_url__ = None;
                let mut url_expires_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::WorkItemId => {
                            if work_item_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("workItemId"));
                            }
                            work_item_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Filename => {
                            if filename__.is_some() {
                                return Err(serde::de::Error::duplicate_field("filename"));
                            }
                            filename__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ContentType => {
                            if content_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("contentType"));
                            }
                            content_type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SizeBytes => {
                            if size_bytes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sizeBytes"));
                            }
                            size_bytes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Source => {
                            if source__.is_some() {
                                return Err(serde::de::Error::duplicate_field("source"));
                            }
                            source__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SharkfinAttachmentId => {
                            if sharkfin_attachment_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sharkfinAttachmentId"));
                            }
                            sharkfin_attachment_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedBy => {
                            if created_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdBy"));
                            }
                            created_by__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = map_.next_value()?;
                        }
                        GeneratedField::Url => {
                            if url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("url"));
                            }
                            url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DownloadUrl => {
                            if download_url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("downloadUrl"));
                            }
                            download_url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UrlExpiresAt => {
                            if url_expires_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("urlExpiresAt"));
                            }
                            url_expires_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WorkItemAttachment {
                    id: id__.unwrap_or_default(),
                    work_item_id: work_item_id__.unwrap_or_default(),
                    filename: filename__.unwrap_or_default(),
                    content_type: content_type__.unwrap_or_default(),
                    size_bytes: size_bytes__.unwrap_or_default(),
                    source: source__.unwrap_or_default(),
                    sharkfin_attachment_id: sharkfin_attachment_id__.unwrap_or_default(),
                    created_by: created_by__.unwrap_or_default(),
                    created_at: created_at__,
                    url: url__.unwrap_or_default(),
                    download_url: download_url__.unwrap_or_default(),
                    url_expires_at: url_expires_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.WorkItemAttachment", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WorkItemExternalLink {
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
        if !self.work_item_id.is_empty() {
            len += 1;
        }
        if !self.service_type.is_empty() {
            len += 1;
        }
        if !self.adapter.is_empty() {
            len += 1;
        }
        if !self.external_id.is_empty() {
            len += 1;
        }
        if !self.url.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.WorkItemExternalLink", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.work_item_id.is_empty() {
            struct_ser.serialize_field("work_item_id", &self.work_item_id)?;
        }
        if !self.service_type.is_empty() {
            struct_ser.serialize_field("service_type", &self.service_type)?;
        }
        if !self.adapter.is_empty() {
            struct_ser.serialize_field("adapter", &self.adapter)?;
        }
        if !self.external_id.is_empty() {
            struct_ser.serialize_field("external_id", &self.external_id)?;
        }
        if !self.url.is_empty() {
            struct_ser.serialize_field("url", &self.url)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WorkItemExternalLink {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "work_item_id",
            "workItemId",
            "service_type",
            "serviceType",
            "adapter",
            "external_id",
            "externalId",
            "url",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            WorkItemId,
            ServiceType,
            Adapter,
            ExternalId,
            Url,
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
                            "workItemId" | "work_item_id" => Ok(GeneratedField::WorkItemId),
                            "serviceType" | "service_type" => Ok(GeneratedField::ServiceType),
                            "adapter" => Ok(GeneratedField::Adapter),
                            "externalId" | "external_id" => Ok(GeneratedField::ExternalId),
                            "url" => Ok(GeneratedField::Url),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WorkItemExternalLink;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.WorkItemExternalLink")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WorkItemExternalLink, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut work_item_id__ = None;
                let mut service_type__ = None;
                let mut adapter__ = None;
                let mut external_id__ = None;
                let mut url__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::WorkItemId => {
                            if work_item_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("workItemId"));
                            }
                            work_item_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ServiceType => {
                            if service_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("serviceType"));
                            }
                            service_type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Adapter => {
                            if adapter__.is_some() {
                                return Err(serde::de::Error::duplicate_field("adapter"));
                            }
                            adapter__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExternalId => {
                            if external_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("externalId"));
                            }
                            external_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Url => {
                            if url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("url"));
                            }
                            url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WorkItemExternalLink {
                    id: id__.unwrap_or_default(),
                    work_item_id: work_item_id__.unwrap_or_default(),
                    service_type: service_type__.unwrap_or_default(),
                    adapter: adapter__.unwrap_or_default(),
                    external_id: external_id__.unwrap_or_default(),
                    url: url__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.WorkItemExternalLink", FIELDS, GeneratedVisitor)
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
        if !self.tags.is_empty() {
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
        if !self.tags.is_empty() {
            struct_ser.serialize_field("tags", &self.tags)?;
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
            "tags",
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
            Tags,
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
                            "tags" => Ok(GeneratedField::Tags),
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
                let mut tags__ = None;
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
                        GeneratedField::Tags => {
                            if tags__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tags"));
                            }
                            tags__ = Some(map_.next_value()?);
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
                    tags: tags__.unwrap_or_default(),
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
        if self.subject.is_some() {
            len += 1;
        }
        if !self.tags.is_empty() {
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
        if let Some(v) = self.subject.as_ref() {
            struct_ser.serialize_field("subject", v)?;
        }
        if !self.tags.is_empty() {
            struct_ser.serialize_field("tags", &self.tags)?;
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
            "subject",
            "tags",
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
            Subject,
            Tags,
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
                            "subject" => Ok(GeneratedField::Subject),
                            "tags" => Ok(GeneratedField::Tags),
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
                let mut subject__ = None;
                let mut tags__ = None;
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
                        GeneratedField::Subject => {
                            if subject__.is_some() {
                                return Err(serde::de::Error::duplicate_field("subject"));
                            }
                            subject__ = map_.next_value()?;
                        }
                        GeneratedField::Tags => {
                            if tags__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tags"));
                            }
                            tags__ = Some(map_.next_value()?);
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
                    subject: subject__,
                    tags: tags__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.WorkItemRow", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WorkItemSharkfinLink {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.channel.is_empty() {
            len += 1;
        }
        if self.seq != 0 {
            len += 1;
        }
        if !self.url.is_empty() {
            len += 1;
        }
        if !self.source.is_empty() {
            len += 1;
        }
        if !self.gate_card_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.flow.v1.WorkItemSharkfinLink", len)?;
        if !self.channel.is_empty() {
            struct_ser.serialize_field("channel", &self.channel)?;
        }
        if self.seq != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("seq", ToString::to_string(&self.seq).as_str())?;
        }
        if !self.url.is_empty() {
            struct_ser.serialize_field("url", &self.url)?;
        }
        if !self.source.is_empty() {
            struct_ser.serialize_field("source", &self.source)?;
        }
        if !self.gate_card_id.is_empty() {
            struct_ser.serialize_field("gate_card_id", &self.gate_card_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WorkItemSharkfinLink {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "channel",
            "seq",
            "url",
            "source",
            "gate_card_id",
            "gateCardId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Channel,
            Seq,
            Url,
            Source,
            GateCardId,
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
                            "channel" => Ok(GeneratedField::Channel),
                            "seq" => Ok(GeneratedField::Seq),
                            "url" => Ok(GeneratedField::Url),
                            "source" => Ok(GeneratedField::Source),
                            "gateCardId" | "gate_card_id" => Ok(GeneratedField::GateCardId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WorkItemSharkfinLink;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.flow.v1.WorkItemSharkfinLink")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WorkItemSharkfinLink, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut channel__ = None;
                let mut seq__ = None;
                let mut url__ = None;
                let mut source__ = None;
                let mut gate_card_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Channel => {
                            if channel__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channel"));
                            }
                            channel__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Seq => {
                            if seq__.is_some() {
                                return Err(serde::de::Error::duplicate_field("seq"));
                            }
                            seq__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Url => {
                            if url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("url"));
                            }
                            url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Source => {
                            if source__.is_some() {
                                return Err(serde::de::Error::duplicate_field("source"));
                            }
                            source__ = Some(map_.next_value()?);
                        }
                        GeneratedField::GateCardId => {
                            if gate_card_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("gateCardId"));
                            }
                            gate_card_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WorkItemSharkfinLink {
                    channel: channel__.unwrap_or_default(),
                    seq: seq__.unwrap_or_default(),
                    url: url__.unwrap_or_default(),
                    source: source__.unwrap_or_default(),
                    gate_card_id: gate_card_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.WorkItemSharkfinLink", FIELDS, GeneratedVisitor)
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
