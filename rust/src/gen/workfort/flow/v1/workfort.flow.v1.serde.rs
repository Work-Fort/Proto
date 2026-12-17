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
                })
            }
        }
        deserializer.deserialize_struct("workfort.flow.v1.WorkItemRef", FIELDS, GeneratedVisitor)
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
