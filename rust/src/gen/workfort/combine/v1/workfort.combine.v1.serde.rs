// @generated
impl serde::Serialize for CollaboratorEvent {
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
        if !self.action.is_empty() {
            len += 1;
        }
        if self.repository.is_some() {
            len += 1;
        }
        if self.sender.is_some() {
            len += 1;
        }
        if self.collaborator.is_some() {
            len += 1;
        }
        if !self.access_level.is_empty() {
            len += 1;
        }
        if self.forge_extra.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.CollaboratorEvent", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.action.is_empty() {
            struct_ser.serialize_field("action", &self.action)?;
        }
        if let Some(v) = self.repository.as_ref() {
            struct_ser.serialize_field("repository", v)?;
        }
        if let Some(v) = self.sender.as_ref() {
            struct_ser.serialize_field("sender", v)?;
        }
        if let Some(v) = self.collaborator.as_ref() {
            struct_ser.serialize_field("collaborator", v)?;
        }
        if !self.access_level.is_empty() {
            struct_ser.serialize_field("access_level", &self.access_level)?;
        }
        if let Some(v) = self.forge_extra.as_ref() {
            struct_ser.serialize_field("forge_extra", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CollaboratorEvent {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "action",
            "repository",
            "sender",
            "collaborator",
            "access_level",
            "accessLevel",
            "forge_extra",
            "forgeExtra",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            Action,
            Repository,
            Sender,
            Collaborator,
            AccessLevel,
            ForgeExtra,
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
                            "action" => Ok(GeneratedField::Action),
                            "repository" => Ok(GeneratedField::Repository),
                            "sender" => Ok(GeneratedField::Sender),
                            "collaborator" => Ok(GeneratedField::Collaborator),
                            "accessLevel" | "access_level" => Ok(GeneratedField::AccessLevel),
                            "forgeExtra" | "forge_extra" => Ok(GeneratedField::ForgeExtra),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CollaboratorEvent;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.CollaboratorEvent")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CollaboratorEvent, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut action__ = None;
                let mut repository__ = None;
                let mut sender__ = None;
                let mut collaborator__ = None;
                let mut access_level__ = None;
                let mut forge_extra__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::Action => {
                            if action__.is_some() {
                                return Err(serde::de::Error::duplicate_field("action"));
                            }
                            action__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Repository => {
                            if repository__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repository"));
                            }
                            repository__ = map_.next_value()?;
                        }
                        GeneratedField::Sender => {
                            if sender__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sender"));
                            }
                            sender__ = map_.next_value()?;
                        }
                        GeneratedField::Collaborator => {
                            if collaborator__.is_some() {
                                return Err(serde::de::Error::duplicate_field("collaborator"));
                            }
                            collaborator__ = map_.next_value()?;
                        }
                        GeneratedField::AccessLevel => {
                            if access_level__.is_some() {
                                return Err(serde::de::Error::duplicate_field("accessLevel"));
                            }
                            access_level__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ForgeExtra => {
                            if forge_extra__.is_some() {
                                return Err(serde::de::Error::duplicate_field("forgeExtra"));
                            }
                            forge_extra__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CollaboratorEvent {
                    meta: meta__,
                    action: action__.unwrap_or_default(),
                    repository: repository__,
                    sender: sender__,
                    collaborator: collaborator__,
                    access_level: access_level__.unwrap_or_default(),
                    forge_extra: forge_extra__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.CollaboratorEvent", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CommentInfo {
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
        if !self.body.is_empty() {
            len += 1;
        }
        if self.author.is_some() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.CommentInfo", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.body.is_empty() {
            struct_ser.serialize_field("body", &self.body)?;
        }
        if let Some(v) = self.author.as_ref() {
            struct_ser.serialize_field("author", v)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CommentInfo {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "body",
            "author",
            "created_at",
            "createdAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Body,
            Author,
            CreatedAt,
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
                            "body" => Ok(GeneratedField::Body),
                            "author" => Ok(GeneratedField::Author),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CommentInfo;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.CommentInfo")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CommentInfo, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut body__ = None;
                let mut author__ = None;
                let mut created_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Author => {
                            if author__.is_some() {
                                return Err(serde::de::Error::duplicate_field("author"));
                            }
                            author__ = map_.next_value()?;
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CommentInfo {
                    id: id__.unwrap_or_default(),
                    body: body__.unwrap_or_default(),
                    author: author__,
                    created_at: created_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.CommentInfo", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CommitAuthor {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.email.is_empty() {
            len += 1;
        }
        if self.date.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.CommitAuthor", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.email.is_empty() {
            struct_ser.serialize_field("email", &self.email)?;
        }
        if let Some(v) = self.date.as_ref() {
            struct_ser.serialize_field("date", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CommitAuthor {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "email",
            "date",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Email,
            Date,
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
                            "name" => Ok(GeneratedField::Name),
                            "email" => Ok(GeneratedField::Email),
                            "date" => Ok(GeneratedField::Date),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CommitAuthor;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.CommitAuthor")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CommitAuthor, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut email__ = None;
                let mut date__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Email => {
                            if email__.is_some() {
                                return Err(serde::de::Error::duplicate_field("email"));
                            }
                            email__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Date => {
                            if date__.is_some() {
                                return Err(serde::de::Error::duplicate_field("date"));
                            }
                            date__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CommitAuthor {
                    name: name__.unwrap_or_default(),
                    email: email__.unwrap_or_default(),
                    date: date__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.CommitAuthor", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CommitInfo {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.sha.is_empty() {
            len += 1;
        }
        if !self.title.is_empty() {
            len += 1;
        }
        if !self.message.is_empty() {
            len += 1;
        }
        if self.author.is_some() {
            len += 1;
        }
        if self.committer.is_some() {
            len += 1;
        }
        if self.timestamp.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.CommitInfo", len)?;
        if !self.sha.is_empty() {
            struct_ser.serialize_field("sha", &self.sha)?;
        }
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.message.is_empty() {
            struct_ser.serialize_field("message", &self.message)?;
        }
        if let Some(v) = self.author.as_ref() {
            struct_ser.serialize_field("author", v)?;
        }
        if let Some(v) = self.committer.as_ref() {
            struct_ser.serialize_field("committer", v)?;
        }
        if let Some(v) = self.timestamp.as_ref() {
            struct_ser.serialize_field("timestamp", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CommitInfo {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "sha",
            "title",
            "message",
            "author",
            "committer",
            "timestamp",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Sha,
            Title,
            Message,
            Author,
            Committer,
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
                            "sha" => Ok(GeneratedField::Sha),
                            "title" => Ok(GeneratedField::Title),
                            "message" => Ok(GeneratedField::Message),
                            "author" => Ok(GeneratedField::Author),
                            "committer" => Ok(GeneratedField::Committer),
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
            type Value = CommitInfo;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.CommitInfo")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CommitInfo, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut sha__ = None;
                let mut title__ = None;
                let mut message__ = None;
                let mut author__ = None;
                let mut committer__ = None;
                let mut timestamp__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Sha => {
                            if sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sha"));
                            }
                            sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Message => {
                            if message__.is_some() {
                                return Err(serde::de::Error::duplicate_field("message"));
                            }
                            message__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Author => {
                            if author__.is_some() {
                                return Err(serde::de::Error::duplicate_field("author"));
                            }
                            author__ = map_.next_value()?;
                        }
                        GeneratedField::Committer => {
                            if committer__.is_some() {
                                return Err(serde::de::Error::duplicate_field("committer"));
                            }
                            committer__ = map_.next_value()?;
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
                Ok(CommitInfo {
                    sha: sha__.unwrap_or_default(),
                    title: title__.unwrap_or_default(),
                    message: message__.unwrap_or_default(),
                    author: author__,
                    committer: committer__,
                    timestamp: timestamp__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.CommitInfo", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for IssueEvent {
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
        if !self.action.is_empty() {
            len += 1;
        }
        if self.repository.is_some() {
            len += 1;
        }
        if self.sender.is_some() {
            len += 1;
        }
        if self.issue.is_some() {
            len += 1;
        }
        if !self.old_status.is_empty() {
            len += 1;
        }
        if !self.new_status.is_empty() {
            len += 1;
        }
        if !self.resolution.is_empty() {
            len += 1;
        }
        if self.comment.is_some() {
            len += 1;
        }
        if self.forge_extra.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.IssueEvent", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.action.is_empty() {
            struct_ser.serialize_field("action", &self.action)?;
        }
        if let Some(v) = self.repository.as_ref() {
            struct_ser.serialize_field("repository", v)?;
        }
        if let Some(v) = self.sender.as_ref() {
            struct_ser.serialize_field("sender", v)?;
        }
        if let Some(v) = self.issue.as_ref() {
            struct_ser.serialize_field("issue", v)?;
        }
        if !self.old_status.is_empty() {
            struct_ser.serialize_field("old_status", &self.old_status)?;
        }
        if !self.new_status.is_empty() {
            struct_ser.serialize_field("new_status", &self.new_status)?;
        }
        if !self.resolution.is_empty() {
            struct_ser.serialize_field("resolution", &self.resolution)?;
        }
        if let Some(v) = self.comment.as_ref() {
            struct_ser.serialize_field("comment", v)?;
        }
        if let Some(v) = self.forge_extra.as_ref() {
            struct_ser.serialize_field("forge_extra", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for IssueEvent {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "action",
            "repository",
            "sender",
            "issue",
            "old_status",
            "oldStatus",
            "new_status",
            "newStatus",
            "resolution",
            "comment",
            "forge_extra",
            "forgeExtra",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            Action,
            Repository,
            Sender,
            Issue,
            OldStatus,
            NewStatus,
            Resolution,
            Comment,
            ForgeExtra,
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
                            "action" => Ok(GeneratedField::Action),
                            "repository" => Ok(GeneratedField::Repository),
                            "sender" => Ok(GeneratedField::Sender),
                            "issue" => Ok(GeneratedField::Issue),
                            "oldStatus" | "old_status" => Ok(GeneratedField::OldStatus),
                            "newStatus" | "new_status" => Ok(GeneratedField::NewStatus),
                            "resolution" => Ok(GeneratedField::Resolution),
                            "comment" => Ok(GeneratedField::Comment),
                            "forgeExtra" | "forge_extra" => Ok(GeneratedField::ForgeExtra),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = IssueEvent;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.IssueEvent")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<IssueEvent, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut action__ = None;
                let mut repository__ = None;
                let mut sender__ = None;
                let mut issue__ = None;
                let mut old_status__ = None;
                let mut new_status__ = None;
                let mut resolution__ = None;
                let mut comment__ = None;
                let mut forge_extra__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::Action => {
                            if action__.is_some() {
                                return Err(serde::de::Error::duplicate_field("action"));
                            }
                            action__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Repository => {
                            if repository__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repository"));
                            }
                            repository__ = map_.next_value()?;
                        }
                        GeneratedField::Sender => {
                            if sender__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sender"));
                            }
                            sender__ = map_.next_value()?;
                        }
                        GeneratedField::Issue => {
                            if issue__.is_some() {
                                return Err(serde::de::Error::duplicate_field("issue"));
                            }
                            issue__ = map_.next_value()?;
                        }
                        GeneratedField::OldStatus => {
                            if old_status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("oldStatus"));
                            }
                            old_status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NewStatus => {
                            if new_status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("newStatus"));
                            }
                            new_status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Resolution => {
                            if resolution__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resolution"));
                            }
                            resolution__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Comment => {
                            if comment__.is_some() {
                                return Err(serde::de::Error::duplicate_field("comment"));
                            }
                            comment__ = map_.next_value()?;
                        }
                        GeneratedField::ForgeExtra => {
                            if forge_extra__.is_some() {
                                return Err(serde::de::Error::duplicate_field("forgeExtra"));
                            }
                            forge_extra__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(IssueEvent {
                    meta: meta__,
                    action: action__.unwrap_or_default(),
                    repository: repository__,
                    sender: sender__,
                    issue: issue__,
                    old_status: old_status__.unwrap_or_default(),
                    new_status: new_status__.unwrap_or_default(),
                    resolution: resolution__.unwrap_or_default(),
                    comment: comment__,
                    forge_extra: forge_extra__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.IssueEvent", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for IssueInfo {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.number != 0 {
            len += 1;
        }
        if !self.title.is_empty() {
            len += 1;
        }
        if !self.body.is_empty() {
            len += 1;
        }
        if !self.status.is_empty() {
            len += 1;
        }
        if !self.resolution.is_empty() {
            len += 1;
        }
        if self.author.is_some() {
            len += 1;
        }
        if self.assignee.is_some() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        if self.closed_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.IssueInfo", len)?;
        if self.number != 0 {
            struct_ser.serialize_field("number", &self.number)?;
        }
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.body.is_empty() {
            struct_ser.serialize_field("body", &self.body)?;
        }
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if !self.resolution.is_empty() {
            struct_ser.serialize_field("resolution", &self.resolution)?;
        }
        if let Some(v) = self.author.as_ref() {
            struct_ser.serialize_field("author", v)?;
        }
        if let Some(v) = self.assignee.as_ref() {
            struct_ser.serialize_field("assignee", v)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        if let Some(v) = self.closed_at.as_ref() {
            struct_ser.serialize_field("closed_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for IssueInfo {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "number",
            "title",
            "body",
            "status",
            "resolution",
            "author",
            "assignee",
            "labels",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
            "closed_at",
            "closedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Number,
            Title,
            Body,
            Status,
            Resolution,
            Author,
            Assignee,
            Labels,
            CreatedAt,
            UpdatedAt,
            ClosedAt,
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
                            "number" => Ok(GeneratedField::Number),
                            "title" => Ok(GeneratedField::Title),
                            "body" => Ok(GeneratedField::Body),
                            "status" => Ok(GeneratedField::Status),
                            "resolution" => Ok(GeneratedField::Resolution),
                            "author" => Ok(GeneratedField::Author),
                            "assignee" => Ok(GeneratedField::Assignee),
                            "labels" => Ok(GeneratedField::Labels),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            "closedAt" | "closed_at" => Ok(GeneratedField::ClosedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = IssueInfo;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.IssueInfo")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<IssueInfo, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut number__ = None;
                let mut title__ = None;
                let mut body__ = None;
                let mut status__ = None;
                let mut resolution__ = None;
                let mut author__ = None;
                let mut assignee__ = None;
                let mut labels__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                let mut closed_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Number => {
                            if number__.is_some() {
                                return Err(serde::de::Error::duplicate_field("number"));
                            }
                            number__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Resolution => {
                            if resolution__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resolution"));
                            }
                            resolution__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Author => {
                            if author__.is_some() {
                                return Err(serde::de::Error::duplicate_field("author"));
                            }
                            author__ = map_.next_value()?;
                        }
                        GeneratedField::Assignee => {
                            if assignee__.is_some() {
                                return Err(serde::de::Error::duplicate_field("assignee"));
                            }
                            assignee__ = map_.next_value()?;
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(map_.next_value()?);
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
                        GeneratedField::ClosedAt => {
                            if closed_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("closedAt"));
                            }
                            closed_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(IssueInfo {
                    number: number__.unwrap_or_default(),
                    title: title__.unwrap_or_default(),
                    body: body__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    resolution: resolution__.unwrap_or_default(),
                    author: author__,
                    assignee: assignee__,
                    labels: labels__.unwrap_or_default(),
                    created_at: created_at__,
                    updated_at: updated_at__,
                    closed_at: closed_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.IssueInfo", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PullRequestEvent {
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
        if !self.action.is_empty() {
            len += 1;
        }
        if self.repository.is_some() {
            len += 1;
        }
        if self.sender.is_some() {
            len += 1;
        }
        if self.pull_request.is_some() {
            len += 1;
        }
        if self.forge_extra.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.PullRequestEvent", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.action.is_empty() {
            struct_ser.serialize_field("action", &self.action)?;
        }
        if let Some(v) = self.repository.as_ref() {
            struct_ser.serialize_field("repository", v)?;
        }
        if let Some(v) = self.sender.as_ref() {
            struct_ser.serialize_field("sender", v)?;
        }
        if let Some(v) = self.pull_request.as_ref() {
            struct_ser.serialize_field("pull_request", v)?;
        }
        if let Some(v) = self.forge_extra.as_ref() {
            struct_ser.serialize_field("forge_extra", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PullRequestEvent {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "action",
            "repository",
            "sender",
            "pull_request",
            "pullRequest",
            "forge_extra",
            "forgeExtra",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            Action,
            Repository,
            Sender,
            PullRequest,
            ForgeExtra,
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
                            "action" => Ok(GeneratedField::Action),
                            "repository" => Ok(GeneratedField::Repository),
                            "sender" => Ok(GeneratedField::Sender),
                            "pullRequest" | "pull_request" => Ok(GeneratedField::PullRequest),
                            "forgeExtra" | "forge_extra" => Ok(GeneratedField::ForgeExtra),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PullRequestEvent;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.PullRequestEvent")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PullRequestEvent, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut action__ = None;
                let mut repository__ = None;
                let mut sender__ = None;
                let mut pull_request__ = None;
                let mut forge_extra__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::Action => {
                            if action__.is_some() {
                                return Err(serde::de::Error::duplicate_field("action"));
                            }
                            action__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Repository => {
                            if repository__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repository"));
                            }
                            repository__ = map_.next_value()?;
                        }
                        GeneratedField::Sender => {
                            if sender__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sender"));
                            }
                            sender__ = map_.next_value()?;
                        }
                        GeneratedField::PullRequest => {
                            if pull_request__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pullRequest"));
                            }
                            pull_request__ = map_.next_value()?;
                        }
                        GeneratedField::ForgeExtra => {
                            if forge_extra__.is_some() {
                                return Err(serde::de::Error::duplicate_field("forgeExtra"));
                            }
                            forge_extra__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PullRequestEvent {
                    meta: meta__,
                    action: action__.unwrap_or_default(),
                    repository: repository__,
                    sender: sender__,
                    pull_request: pull_request__,
                    forge_extra: forge_extra__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.PullRequestEvent", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PullRequestInfo {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.number != 0 {
            len += 1;
        }
        if !self.title.is_empty() {
            len += 1;
        }
        if !self.body.is_empty() {
            len += 1;
        }
        if !self.source_branch.is_empty() {
            len += 1;
        }
        if !self.target_branch.is_empty() {
            len += 1;
        }
        if !self.status.is_empty() {
            len += 1;
        }
        if self.merge_method.is_some() {
            len += 1;
        }
        if self.author.is_some() {
            len += 1;
        }
        if self.merged_by.is_some() {
            len += 1;
        }
        if self.assignee.is_some() {
            len += 1;
        }
        if !self.head_sha.is_empty() {
            len += 1;
        }
        if !self.merge_commit_sha.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        if self.merged_at.is_some() {
            len += 1;
        }
        if self.closed_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.PullRequestInfo", len)?;
        if self.number != 0 {
            struct_ser.serialize_field("number", &self.number)?;
        }
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.body.is_empty() {
            struct_ser.serialize_field("body", &self.body)?;
        }
        if !self.source_branch.is_empty() {
            struct_ser.serialize_field("source_branch", &self.source_branch)?;
        }
        if !self.target_branch.is_empty() {
            struct_ser.serialize_field("target_branch", &self.target_branch)?;
        }
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if let Some(v) = self.merge_method.as_ref() {
            struct_ser.serialize_field("merge_method", v)?;
        }
        if let Some(v) = self.author.as_ref() {
            struct_ser.serialize_field("author", v)?;
        }
        if let Some(v) = self.merged_by.as_ref() {
            struct_ser.serialize_field("merged_by", v)?;
        }
        if let Some(v) = self.assignee.as_ref() {
            struct_ser.serialize_field("assignee", v)?;
        }
        if !self.head_sha.is_empty() {
            struct_ser.serialize_field("head_sha", &self.head_sha)?;
        }
        if !self.merge_commit_sha.is_empty() {
            struct_ser.serialize_field("merge_commit_sha", &self.merge_commit_sha)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        if let Some(v) = self.merged_at.as_ref() {
            struct_ser.serialize_field("merged_at", v)?;
        }
        if let Some(v) = self.closed_at.as_ref() {
            struct_ser.serialize_field("closed_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PullRequestInfo {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "number",
            "title",
            "body",
            "source_branch",
            "sourceBranch",
            "target_branch",
            "targetBranch",
            "status",
            "merge_method",
            "mergeMethod",
            "author",
            "merged_by",
            "mergedBy",
            "assignee",
            "head_sha",
            "headSha",
            "merge_commit_sha",
            "mergeCommitSha",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
            "merged_at",
            "mergedAt",
            "closed_at",
            "closedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Number,
            Title,
            Body,
            SourceBranch,
            TargetBranch,
            Status,
            MergeMethod,
            Author,
            MergedBy,
            Assignee,
            HeadSha,
            MergeCommitSha,
            CreatedAt,
            UpdatedAt,
            MergedAt,
            ClosedAt,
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
                            "number" => Ok(GeneratedField::Number),
                            "title" => Ok(GeneratedField::Title),
                            "body" => Ok(GeneratedField::Body),
                            "sourceBranch" | "source_branch" => Ok(GeneratedField::SourceBranch),
                            "targetBranch" | "target_branch" => Ok(GeneratedField::TargetBranch),
                            "status" => Ok(GeneratedField::Status),
                            "mergeMethod" | "merge_method" => Ok(GeneratedField::MergeMethod),
                            "author" => Ok(GeneratedField::Author),
                            "mergedBy" | "merged_by" => Ok(GeneratedField::MergedBy),
                            "assignee" => Ok(GeneratedField::Assignee),
                            "headSha" | "head_sha" => Ok(GeneratedField::HeadSha),
                            "mergeCommitSha" | "merge_commit_sha" => Ok(GeneratedField::MergeCommitSha),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            "mergedAt" | "merged_at" => Ok(GeneratedField::MergedAt),
                            "closedAt" | "closed_at" => Ok(GeneratedField::ClosedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PullRequestInfo;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.PullRequestInfo")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PullRequestInfo, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut number__ = None;
                let mut title__ = None;
                let mut body__ = None;
                let mut source_branch__ = None;
                let mut target_branch__ = None;
                let mut status__ = None;
                let mut merge_method__ = None;
                let mut author__ = None;
                let mut merged_by__ = None;
                let mut assignee__ = None;
                let mut head_sha__ = None;
                let mut merge_commit_sha__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                let mut merged_at__ = None;
                let mut closed_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Number => {
                            if number__.is_some() {
                                return Err(serde::de::Error::duplicate_field("number"));
                            }
                            number__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SourceBranch => {
                            if source_branch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sourceBranch"));
                            }
                            source_branch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TargetBranch => {
                            if target_branch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("targetBranch"));
                            }
                            target_branch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MergeMethod => {
                            if merge_method__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mergeMethod"));
                            }
                            merge_method__ = map_.next_value()?;
                        }
                        GeneratedField::Author => {
                            if author__.is_some() {
                                return Err(serde::de::Error::duplicate_field("author"));
                            }
                            author__ = map_.next_value()?;
                        }
                        GeneratedField::MergedBy => {
                            if merged_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mergedBy"));
                            }
                            merged_by__ = map_.next_value()?;
                        }
                        GeneratedField::Assignee => {
                            if assignee__.is_some() {
                                return Err(serde::de::Error::duplicate_field("assignee"));
                            }
                            assignee__ = map_.next_value()?;
                        }
                        GeneratedField::HeadSha => {
                            if head_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("headSha"));
                            }
                            head_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MergeCommitSha => {
                            if merge_commit_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mergeCommitSha"));
                            }
                            merge_commit_sha__ = Some(map_.next_value()?);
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
                        GeneratedField::MergedAt => {
                            if merged_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mergedAt"));
                            }
                            merged_at__ = map_.next_value()?;
                        }
                        GeneratedField::ClosedAt => {
                            if closed_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("closedAt"));
                            }
                            closed_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PullRequestInfo {
                    number: number__.unwrap_or_default(),
                    title: title__.unwrap_or_default(),
                    body: body__.unwrap_or_default(),
                    source_branch: source_branch__.unwrap_or_default(),
                    target_branch: target_branch__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    merge_method: merge_method__,
                    author: author__,
                    merged_by: merged_by__,
                    assignee: assignee__,
                    head_sha: head_sha__.unwrap_or_default(),
                    merge_commit_sha: merge_commit_sha__.unwrap_or_default(),
                    created_at: created_at__,
                    updated_at: updated_at__,
                    merged_at: merged_at__,
                    closed_at: closed_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.PullRequestInfo", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PullRequestReviewEvent {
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
        if !self.action.is_empty() {
            len += 1;
        }
        if self.repository.is_some() {
            len += 1;
        }
        if self.sender.is_some() {
            len += 1;
        }
        if self.pull_request.is_some() {
            len += 1;
        }
        if self.review.is_some() {
            len += 1;
        }
        if self.forge_extra.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.PullRequestReviewEvent", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.action.is_empty() {
            struct_ser.serialize_field("action", &self.action)?;
        }
        if let Some(v) = self.repository.as_ref() {
            struct_ser.serialize_field("repository", v)?;
        }
        if let Some(v) = self.sender.as_ref() {
            struct_ser.serialize_field("sender", v)?;
        }
        if let Some(v) = self.pull_request.as_ref() {
            struct_ser.serialize_field("pull_request", v)?;
        }
        if let Some(v) = self.review.as_ref() {
            struct_ser.serialize_field("review", v)?;
        }
        if let Some(v) = self.forge_extra.as_ref() {
            struct_ser.serialize_field("forge_extra", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PullRequestReviewEvent {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "action",
            "repository",
            "sender",
            "pull_request",
            "pullRequest",
            "review",
            "forge_extra",
            "forgeExtra",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            Action,
            Repository,
            Sender,
            PullRequest,
            Review,
            ForgeExtra,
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
                            "action" => Ok(GeneratedField::Action),
                            "repository" => Ok(GeneratedField::Repository),
                            "sender" => Ok(GeneratedField::Sender),
                            "pullRequest" | "pull_request" => Ok(GeneratedField::PullRequest),
                            "review" => Ok(GeneratedField::Review),
                            "forgeExtra" | "forge_extra" => Ok(GeneratedField::ForgeExtra),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PullRequestReviewEvent;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.PullRequestReviewEvent")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PullRequestReviewEvent, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut action__ = None;
                let mut repository__ = None;
                let mut sender__ = None;
                let mut pull_request__ = None;
                let mut review__ = None;
                let mut forge_extra__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::Action => {
                            if action__.is_some() {
                                return Err(serde::de::Error::duplicate_field("action"));
                            }
                            action__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Repository => {
                            if repository__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repository"));
                            }
                            repository__ = map_.next_value()?;
                        }
                        GeneratedField::Sender => {
                            if sender__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sender"));
                            }
                            sender__ = map_.next_value()?;
                        }
                        GeneratedField::PullRequest => {
                            if pull_request__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pullRequest"));
                            }
                            pull_request__ = map_.next_value()?;
                        }
                        GeneratedField::Review => {
                            if review__.is_some() {
                                return Err(serde::de::Error::duplicate_field("review"));
                            }
                            review__ = map_.next_value()?;
                        }
                        GeneratedField::ForgeExtra => {
                            if forge_extra__.is_some() {
                                return Err(serde::de::Error::duplicate_field("forgeExtra"));
                            }
                            forge_extra__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PullRequestReviewEvent {
                    meta: meta__,
                    action: action__.unwrap_or_default(),
                    repository: repository__,
                    sender: sender__,
                    pull_request: pull_request__,
                    review: review__,
                    forge_extra: forge_extra__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.PullRequestReviewEvent", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RefChanged {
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
        if !self.action.is_empty() {
            len += 1;
        }
        if !self.ref_type.is_empty() {
            len += 1;
        }
        if self.repository.is_some() {
            len += 1;
        }
        if self.sender.is_some() {
            len += 1;
        }
        if !self.r#ref.is_empty() {
            len += 1;
        }
        if !self.before_sha.is_empty() {
            len += 1;
        }
        if !self.after_sha.is_empty() {
            len += 1;
        }
        if self.forge_extra.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.RefChanged", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.action.is_empty() {
            struct_ser.serialize_field("action", &self.action)?;
        }
        if !self.ref_type.is_empty() {
            struct_ser.serialize_field("ref_type", &self.ref_type)?;
        }
        if let Some(v) = self.repository.as_ref() {
            struct_ser.serialize_field("repository", v)?;
        }
        if let Some(v) = self.sender.as_ref() {
            struct_ser.serialize_field("sender", v)?;
        }
        if !self.r#ref.is_empty() {
            struct_ser.serialize_field("ref", &self.r#ref)?;
        }
        if !self.before_sha.is_empty() {
            struct_ser.serialize_field("before_sha", &self.before_sha)?;
        }
        if !self.after_sha.is_empty() {
            struct_ser.serialize_field("after_sha", &self.after_sha)?;
        }
        if let Some(v) = self.forge_extra.as_ref() {
            struct_ser.serialize_field("forge_extra", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RefChanged {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "action",
            "ref_type",
            "refType",
            "repository",
            "sender",
            "ref",
            "before_sha",
            "beforeSha",
            "after_sha",
            "afterSha",
            "forge_extra",
            "forgeExtra",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            Action,
            RefType,
            Repository,
            Sender,
            Ref,
            BeforeSha,
            AfterSha,
            ForgeExtra,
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
                            "action" => Ok(GeneratedField::Action),
                            "refType" | "ref_type" => Ok(GeneratedField::RefType),
                            "repository" => Ok(GeneratedField::Repository),
                            "sender" => Ok(GeneratedField::Sender),
                            "ref" => Ok(GeneratedField::Ref),
                            "beforeSha" | "before_sha" => Ok(GeneratedField::BeforeSha),
                            "afterSha" | "after_sha" => Ok(GeneratedField::AfterSha),
                            "forgeExtra" | "forge_extra" => Ok(GeneratedField::ForgeExtra),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RefChanged;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.RefChanged")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RefChanged, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut action__ = None;
                let mut ref_type__ = None;
                let mut repository__ = None;
                let mut sender__ = None;
                let mut r#ref__ = None;
                let mut before_sha__ = None;
                let mut after_sha__ = None;
                let mut forge_extra__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::Action => {
                            if action__.is_some() {
                                return Err(serde::de::Error::duplicate_field("action"));
                            }
                            action__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RefType => {
                            if ref_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("refType"));
                            }
                            ref_type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Repository => {
                            if repository__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repository"));
                            }
                            repository__ = map_.next_value()?;
                        }
                        GeneratedField::Sender => {
                            if sender__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sender"));
                            }
                            sender__ = map_.next_value()?;
                        }
                        GeneratedField::Ref => {
                            if r#ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ref"));
                            }
                            r#ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BeforeSha => {
                            if before_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("beforeSha"));
                            }
                            before_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AfterSha => {
                            if after_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("afterSha"));
                            }
                            after_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ForgeExtra => {
                            if forge_extra__.is_some() {
                                return Err(serde::de::Error::duplicate_field("forgeExtra"));
                            }
                            forge_extra__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RefChanged {
                    meta: meta__,
                    action: action__.unwrap_or_default(),
                    ref_type: ref_type__.unwrap_or_default(),
                    repository: repository__,
                    sender: sender__,
                    r#ref: r#ref__.unwrap_or_default(),
                    before_sha: before_sha__.unwrap_or_default(),
                    after_sha: after_sha__.unwrap_or_default(),
                    forge_extra: forge_extra__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.RefChanged", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RepoPushed {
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
        if self.repository.is_some() {
            len += 1;
        }
        if self.sender.is_some() {
            len += 1;
        }
        if !self.r#ref.is_empty() {
            len += 1;
        }
        if !self.before_sha.is_empty() {
            len += 1;
        }
        if !self.after_sha.is_empty() {
            len += 1;
        }
        if !self.commits.is_empty() {
            len += 1;
        }
        if self.forge_extra.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.RepoPushed", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if let Some(v) = self.repository.as_ref() {
            struct_ser.serialize_field("repository", v)?;
        }
        if let Some(v) = self.sender.as_ref() {
            struct_ser.serialize_field("sender", v)?;
        }
        if !self.r#ref.is_empty() {
            struct_ser.serialize_field("ref", &self.r#ref)?;
        }
        if !self.before_sha.is_empty() {
            struct_ser.serialize_field("before_sha", &self.before_sha)?;
        }
        if !self.after_sha.is_empty() {
            struct_ser.serialize_field("after_sha", &self.after_sha)?;
        }
        if !self.commits.is_empty() {
            struct_ser.serialize_field("commits", &self.commits)?;
        }
        if let Some(v) = self.forge_extra.as_ref() {
            struct_ser.serialize_field("forge_extra", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RepoPushed {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "repository",
            "sender",
            "ref",
            "before_sha",
            "beforeSha",
            "after_sha",
            "afterSha",
            "commits",
            "forge_extra",
            "forgeExtra",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            Repository,
            Sender,
            Ref,
            BeforeSha,
            AfterSha,
            Commits,
            ForgeExtra,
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
                            "repository" => Ok(GeneratedField::Repository),
                            "sender" => Ok(GeneratedField::Sender),
                            "ref" => Ok(GeneratedField::Ref),
                            "beforeSha" | "before_sha" => Ok(GeneratedField::BeforeSha),
                            "afterSha" | "after_sha" => Ok(GeneratedField::AfterSha),
                            "commits" => Ok(GeneratedField::Commits),
                            "forgeExtra" | "forge_extra" => Ok(GeneratedField::ForgeExtra),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RepoPushed;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.RepoPushed")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RepoPushed, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut repository__ = None;
                let mut sender__ = None;
                let mut r#ref__ = None;
                let mut before_sha__ = None;
                let mut after_sha__ = None;
                let mut commits__ = None;
                let mut forge_extra__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::Repository => {
                            if repository__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repository"));
                            }
                            repository__ = map_.next_value()?;
                        }
                        GeneratedField::Sender => {
                            if sender__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sender"));
                            }
                            sender__ = map_.next_value()?;
                        }
                        GeneratedField::Ref => {
                            if r#ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ref"));
                            }
                            r#ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BeforeSha => {
                            if before_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("beforeSha"));
                            }
                            before_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AfterSha => {
                            if after_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("afterSha"));
                            }
                            after_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Commits => {
                            if commits__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commits"));
                            }
                            commits__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ForgeExtra => {
                            if forge_extra__.is_some() {
                                return Err(serde::de::Error::duplicate_field("forgeExtra"));
                            }
                            forge_extra__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RepoPushed {
                    meta: meta__,
                    repository: repository__,
                    sender: sender__,
                    r#ref: r#ref__.unwrap_or_default(),
                    before_sha: before_sha__.unwrap_or_default(),
                    after_sha: after_sha__.unwrap_or_default(),
                    commits: commits__.unwrap_or_default(),
                    forge_extra: forge_extra__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.RepoPushed", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RepositoryEvent {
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
        if !self.action.is_empty() {
            len += 1;
        }
        if self.repository.is_some() {
            len += 1;
        }
        if self.sender.is_some() {
            len += 1;
        }
        if self.forge_extra.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.RepositoryEvent", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.action.is_empty() {
            struct_ser.serialize_field("action", &self.action)?;
        }
        if let Some(v) = self.repository.as_ref() {
            struct_ser.serialize_field("repository", v)?;
        }
        if let Some(v) = self.sender.as_ref() {
            struct_ser.serialize_field("sender", v)?;
        }
        if let Some(v) = self.forge_extra.as_ref() {
            struct_ser.serialize_field("forge_extra", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RepositoryEvent {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "action",
            "repository",
            "sender",
            "forge_extra",
            "forgeExtra",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            Action,
            Repository,
            Sender,
            ForgeExtra,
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
                            "action" => Ok(GeneratedField::Action),
                            "repository" => Ok(GeneratedField::Repository),
                            "sender" => Ok(GeneratedField::Sender),
                            "forgeExtra" | "forge_extra" => Ok(GeneratedField::ForgeExtra),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RepositoryEvent;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.RepositoryEvent")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RepositoryEvent, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut action__ = None;
                let mut repository__ = None;
                let mut sender__ = None;
                let mut forge_extra__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::Action => {
                            if action__.is_some() {
                                return Err(serde::de::Error::duplicate_field("action"));
                            }
                            action__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Repository => {
                            if repository__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repository"));
                            }
                            repository__ = map_.next_value()?;
                        }
                        GeneratedField::Sender => {
                            if sender__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sender"));
                            }
                            sender__ = map_.next_value()?;
                        }
                        GeneratedField::ForgeExtra => {
                            if forge_extra__.is_some() {
                                return Err(serde::de::Error::duplicate_field("forgeExtra"));
                            }
                            forge_extra__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RepositoryEvent {
                    meta: meta__,
                    action: action__.unwrap_or_default(),
                    repository: repository__,
                    sender: sender__,
                    forge_extra: forge_extra__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.RepositoryEvent", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RepositoryInfo {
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
        if !self.project_name.is_empty() {
            len += 1;
        }
        if !self.description.is_empty() {
            len += 1;
        }
        if !self.default_branch.is_empty() {
            len += 1;
        }
        if self.private {
            len += 1;
        }
        if self.owner.is_some() {
            len += 1;
        }
        if !self.http_url.is_empty() {
            len += 1;
        }
        if !self.ssh_url.is_empty() {
            len += 1;
        }
        if !self.upstream.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.RepositoryInfo", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.project_name.is_empty() {
            struct_ser.serialize_field("project_name", &self.project_name)?;
        }
        if !self.description.is_empty() {
            struct_ser.serialize_field("description", &self.description)?;
        }
        if !self.default_branch.is_empty() {
            struct_ser.serialize_field("default_branch", &self.default_branch)?;
        }
        if self.private {
            struct_ser.serialize_field("private", &self.private)?;
        }
        if let Some(v) = self.owner.as_ref() {
            struct_ser.serialize_field("owner", v)?;
        }
        if !self.http_url.is_empty() {
            struct_ser.serialize_field("http_url", &self.http_url)?;
        }
        if !self.ssh_url.is_empty() {
            struct_ser.serialize_field("ssh_url", &self.ssh_url)?;
        }
        if !self.upstream.is_empty() {
            struct_ser.serialize_field("upstream", &self.upstream)?;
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
impl<'de> serde::Deserialize<'de> for RepositoryInfo {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "name",
            "project_name",
            "projectName",
            "description",
            "default_branch",
            "defaultBranch",
            "private",
            "owner",
            "http_url",
            "httpUrl",
            "ssh_url",
            "sshUrl",
            "upstream",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Name,
            ProjectName,
            Description,
            DefaultBranch,
            Private,
            Owner,
            HttpUrl,
            SshUrl,
            Upstream,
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
                            "name" => Ok(GeneratedField::Name),
                            "projectName" | "project_name" => Ok(GeneratedField::ProjectName),
                            "description" => Ok(GeneratedField::Description),
                            "defaultBranch" | "default_branch" => Ok(GeneratedField::DefaultBranch),
                            "private" => Ok(GeneratedField::Private),
                            "owner" => Ok(GeneratedField::Owner),
                            "httpUrl" | "http_url" => Ok(GeneratedField::HttpUrl),
                            "sshUrl" | "ssh_url" => Ok(GeneratedField::SshUrl),
                            "upstream" => Ok(GeneratedField::Upstream),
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
            type Value = RepositoryInfo;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.RepositoryInfo")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RepositoryInfo, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut name__ = None;
                let mut project_name__ = None;
                let mut description__ = None;
                let mut default_branch__ = None;
                let mut private__ = None;
                let mut owner__ = None;
                let mut http_url__ = None;
                let mut ssh_url__ = None;
                let mut upstream__ = None;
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
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProjectName => {
                            if project_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectName"));
                            }
                            project_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Description => {
                            if description__.is_some() {
                                return Err(serde::de::Error::duplicate_field("description"));
                            }
                            description__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DefaultBranch => {
                            if default_branch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("defaultBranch"));
                            }
                            default_branch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Private => {
                            if private__.is_some() {
                                return Err(serde::de::Error::duplicate_field("private"));
                            }
                            private__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = map_.next_value()?;
                        }
                        GeneratedField::HttpUrl => {
                            if http_url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("httpUrl"));
                            }
                            http_url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SshUrl => {
                            if ssh_url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sshUrl"));
                            }
                            ssh_url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Upstream => {
                            if upstream__.is_some() {
                                return Err(serde::de::Error::duplicate_field("upstream"));
                            }
                            upstream__ = Some(map_.next_value()?);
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
                Ok(RepositoryInfo {
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    project_name: project_name__.unwrap_or_default(),
                    description: description__.unwrap_or_default(),
                    default_branch: default_branch__.unwrap_or_default(),
                    private: private__.unwrap_or_default(),
                    owner: owner__,
                    http_url: http_url__.unwrap_or_default(),
                    ssh_url: ssh_url__.unwrap_or_default(),
                    upstream: upstream__.unwrap_or_default(),
                    created_at: created_at__,
                    updated_at: updated_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.RepositoryInfo", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ReviewInfo {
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
        if self.author.is_some() {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if !self.body.is_empty() {
            len += 1;
        }
        if self.comments_count != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.ReviewInfo", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if let Some(v) = self.author.as_ref() {
            struct_ser.serialize_field("author", v)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if !self.body.is_empty() {
            struct_ser.serialize_field("body", &self.body)?;
        }
        if self.comments_count != 0 {
            struct_ser.serialize_field("comments_count", &self.comments_count)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ReviewInfo {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "author",
            "state",
            "body",
            "comments_count",
            "commentsCount",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Author,
            State,
            Body,
            CommentsCount,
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
                            "author" => Ok(GeneratedField::Author),
                            "state" => Ok(GeneratedField::State),
                            "body" => Ok(GeneratedField::Body),
                            "commentsCount" | "comments_count" => Ok(GeneratedField::CommentsCount),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ReviewInfo;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.ReviewInfo")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ReviewInfo, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut author__ = None;
                let mut state__ = None;
                let mut body__ = None;
                let mut comments_count__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Author => {
                            if author__.is_some() {
                                return Err(serde::de::Error::duplicate_field("author"));
                            }
                            author__ = map_.next_value()?;
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CommentsCount => {
                            if comments_count__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commentsCount"));
                            }
                            comments_count__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ReviewInfo {
                    id: id__.unwrap_or_default(),
                    author: author__,
                    state: state__.unwrap_or_default(),
                    body: body__.unwrap_or_default(),
                    comments_count: comments_count__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.ReviewInfo", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UpstreamEvent {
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
        if !self.id.is_empty() {
            len += 1;
        }
        if self.seq != 0 {
            len += 1;
        }
        if !self.source.is_empty() {
            len += 1;
        }
        if !self.repo.is_empty() {
            len += 1;
        }
        if !self.upstream_repo.is_empty() {
            len += 1;
        }
        if !self.r#type.is_empty() {
            len += 1;
        }
        if !self.action.is_empty() {
            len += 1;
        }
        if !self.result.is_empty() {
            len += 1;
        }
        if self.occurred_at.is_some() {
            len += 1;
        }
        if self.recorded_at.is_some() {
            len += 1;
        }
        if self.backfill {
            len += 1;
        }
        if !self.actor.is_empty() {
            len += 1;
        }
        if !self.author_association.is_empty() {
            len += 1;
        }
        if !self.url.is_empty() {
            len += 1;
        }
        if !self.title.is_empty() {
            len += 1;
        }
        if !self.commit_sha.is_empty() {
            len += 1;
        }
        if !self.branch.is_empty() {
            len += 1;
        }
        if !self.head_repo.is_empty() {
            len += 1;
        }
        if self.number != 0 {
            len += 1;
        }
        if !self.run_id.is_empty() {
            len += 1;
        }
        if self.run_attempt != 0 {
            len += 1;
        }
        if !self.tag.is_empty() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if self.forge_extra.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.UpstreamEvent", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if self.seq != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("seq", ToString::to_string(&self.seq).as_str())?;
        }
        if !self.source.is_empty() {
            struct_ser.serialize_field("source", &self.source)?;
        }
        if !self.repo.is_empty() {
            struct_ser.serialize_field("repo", &self.repo)?;
        }
        if !self.upstream_repo.is_empty() {
            struct_ser.serialize_field("upstream_repo", &self.upstream_repo)?;
        }
        if !self.r#type.is_empty() {
            struct_ser.serialize_field("type", &self.r#type)?;
        }
        if !self.action.is_empty() {
            struct_ser.serialize_field("action", &self.action)?;
        }
        if !self.result.is_empty() {
            struct_ser.serialize_field("result", &self.result)?;
        }
        if let Some(v) = self.occurred_at.as_ref() {
            struct_ser.serialize_field("occurred_at", v)?;
        }
        if let Some(v) = self.recorded_at.as_ref() {
            struct_ser.serialize_field("recorded_at", v)?;
        }
        if self.backfill {
            struct_ser.serialize_field("backfill", &self.backfill)?;
        }
        if !self.actor.is_empty() {
            struct_ser.serialize_field("actor", &self.actor)?;
        }
        if !self.author_association.is_empty() {
            struct_ser.serialize_field("author_association", &self.author_association)?;
        }
        if !self.url.is_empty() {
            struct_ser.serialize_field("url", &self.url)?;
        }
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.commit_sha.is_empty() {
            struct_ser.serialize_field("commit_sha", &self.commit_sha)?;
        }
        if !self.branch.is_empty() {
            struct_ser.serialize_field("branch", &self.branch)?;
        }
        if !self.head_repo.is_empty() {
            struct_ser.serialize_field("head_repo", &self.head_repo)?;
        }
        if self.number != 0 {
            struct_ser.serialize_field("number", &self.number)?;
        }
        if !self.run_id.is_empty() {
            struct_ser.serialize_field("run_id", &self.run_id)?;
        }
        if self.run_attempt != 0 {
            struct_ser.serialize_field("run_attempt", &self.run_attempt)?;
        }
        if !self.tag.is_empty() {
            struct_ser.serialize_field("tag", &self.tag)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if let Some(v) = self.forge_extra.as_ref() {
            struct_ser.serialize_field("forge_extra", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UpstreamEvent {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "id",
            "seq",
            "source",
            "repo",
            "upstream_repo",
            "upstreamRepo",
            "type",
            "action",
            "result",
            "occurred_at",
            "occurredAt",
            "recorded_at",
            "recordedAt",
            "backfill",
            "actor",
            "author_association",
            "authorAssociation",
            "url",
            "title",
            "commit_sha",
            "commitSha",
            "branch",
            "head_repo",
            "headRepo",
            "number",
            "run_id",
            "runId",
            "run_attempt",
            "runAttempt",
            "tag",
            "labels",
            "forge_extra",
            "forgeExtra",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            Id,
            Seq,
            Source,
            Repo,
            UpstreamRepo,
            Type,
            Action,
            Result,
            OccurredAt,
            RecordedAt,
            Backfill,
            Actor,
            AuthorAssociation,
            Url,
            Title,
            CommitSha,
            Branch,
            HeadRepo,
            Number,
            RunId,
            RunAttempt,
            Tag,
            Labels,
            ForgeExtra,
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
                            "id" => Ok(GeneratedField::Id),
                            "seq" => Ok(GeneratedField::Seq),
                            "source" => Ok(GeneratedField::Source),
                            "repo" => Ok(GeneratedField::Repo),
                            "upstreamRepo" | "upstream_repo" => Ok(GeneratedField::UpstreamRepo),
                            "type" => Ok(GeneratedField::Type),
                            "action" => Ok(GeneratedField::Action),
                            "result" => Ok(GeneratedField::Result),
                            "occurredAt" | "occurred_at" => Ok(GeneratedField::OccurredAt),
                            "recordedAt" | "recorded_at" => Ok(GeneratedField::RecordedAt),
                            "backfill" => Ok(GeneratedField::Backfill),
                            "actor" => Ok(GeneratedField::Actor),
                            "authorAssociation" | "author_association" => Ok(GeneratedField::AuthorAssociation),
                            "url" => Ok(GeneratedField::Url),
                            "title" => Ok(GeneratedField::Title),
                            "commitSha" | "commit_sha" => Ok(GeneratedField::CommitSha),
                            "branch" => Ok(GeneratedField::Branch),
                            "headRepo" | "head_repo" => Ok(GeneratedField::HeadRepo),
                            "number" => Ok(GeneratedField::Number),
                            "runId" | "run_id" => Ok(GeneratedField::RunId),
                            "runAttempt" | "run_attempt" => Ok(GeneratedField::RunAttempt),
                            "tag" => Ok(GeneratedField::Tag),
                            "labels" => Ok(GeneratedField::Labels),
                            "forgeExtra" | "forge_extra" => Ok(GeneratedField::ForgeExtra),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UpstreamEvent;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.UpstreamEvent")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UpstreamEvent, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut id__ = None;
                let mut seq__ = None;
                let mut source__ = None;
                let mut repo__ = None;
                let mut upstream_repo__ = None;
                let mut r#type__ = None;
                let mut action__ = None;
                let mut result__ = None;
                let mut occurred_at__ = None;
                let mut recorded_at__ = None;
                let mut backfill__ = None;
                let mut actor__ = None;
                let mut author_association__ = None;
                let mut url__ = None;
                let mut title__ = None;
                let mut commit_sha__ = None;
                let mut branch__ = None;
                let mut head_repo__ = None;
                let mut number__ = None;
                let mut run_id__ = None;
                let mut run_attempt__ = None;
                let mut tag__ = None;
                let mut labels__ = None;
                let mut forge_extra__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Seq => {
                            if seq__.is_some() {
                                return Err(serde::de::Error::duplicate_field("seq"));
                            }
                            seq__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Source => {
                            if source__.is_some() {
                                return Err(serde::de::Error::duplicate_field("source"));
                            }
                            source__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Repo => {
                            if repo__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repo"));
                            }
                            repo__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UpstreamRepo => {
                            if upstream_repo__.is_some() {
                                return Err(serde::de::Error::duplicate_field("upstreamRepo"));
                            }
                            upstream_repo__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Type => {
                            if r#type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("type"));
                            }
                            r#type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Action => {
                            if action__.is_some() {
                                return Err(serde::de::Error::duplicate_field("action"));
                            }
                            action__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Result => {
                            if result__.is_some() {
                                return Err(serde::de::Error::duplicate_field("result"));
                            }
                            result__ = Some(map_.next_value()?);
                        }
                        GeneratedField::OccurredAt => {
                            if occurred_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("occurredAt"));
                            }
                            occurred_at__ = map_.next_value()?;
                        }
                        GeneratedField::RecordedAt => {
                            if recorded_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("recordedAt"));
                            }
                            recorded_at__ = map_.next_value()?;
                        }
                        GeneratedField::Backfill => {
                            if backfill__.is_some() {
                                return Err(serde::de::Error::duplicate_field("backfill"));
                            }
                            backfill__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Actor => {
                            if actor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actor"));
                            }
                            actor__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AuthorAssociation => {
                            if author_association__.is_some() {
                                return Err(serde::de::Error::duplicate_field("authorAssociation"));
                            }
                            author_association__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Url => {
                            if url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("url"));
                            }
                            url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CommitSha => {
                            if commit_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commitSha"));
                            }
                            commit_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Branch => {
                            if branch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("branch"));
                            }
                            branch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HeadRepo => {
                            if head_repo__.is_some() {
                                return Err(serde::de::Error::duplicate_field("headRepo"));
                            }
                            head_repo__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Number => {
                            if number__.is_some() {
                                return Err(serde::de::Error::duplicate_field("number"));
                            }
                            number__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::RunId => {
                            if run_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runId"));
                            }
                            run_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RunAttempt => {
                            if run_attempt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runAttempt"));
                            }
                            run_attempt__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Tag => {
                            if tag__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tag"));
                            }
                            tag__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::ForgeExtra => {
                            if forge_extra__.is_some() {
                                return Err(serde::de::Error::duplicate_field("forgeExtra"));
                            }
                            forge_extra__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UpstreamEvent {
                    meta: meta__,
                    id: id__.unwrap_or_default(),
                    seq: seq__.unwrap_or_default(),
                    source: source__.unwrap_or_default(),
                    repo: repo__.unwrap_or_default(),
                    upstream_repo: upstream_repo__.unwrap_or_default(),
                    r#type: r#type__.unwrap_or_default(),
                    action: action__.unwrap_or_default(),
                    result: result__.unwrap_or_default(),
                    occurred_at: occurred_at__,
                    recorded_at: recorded_at__,
                    backfill: backfill__.unwrap_or_default(),
                    actor: actor__.unwrap_or_default(),
                    author_association: author_association__.unwrap_or_default(),
                    url: url__.unwrap_or_default(),
                    title: title__.unwrap_or_default(),
                    commit_sha: commit_sha__.unwrap_or_default(),
                    branch: branch__.unwrap_or_default(),
                    head_repo: head_repo__.unwrap_or_default(),
                    number: number__.unwrap_or_default(),
                    run_id: run_id__.unwrap_or_default(),
                    run_attempt: run_attempt__.unwrap_or_default(),
                    tag: tag__.unwrap_or_default(),
                    labels: labels__.unwrap_or_default(),
                    forge_extra: forge_extra__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.UpstreamEvent", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UpstreamEventPage {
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
        if !self.feed_id.is_empty() {
            len += 1;
        }
        if self.next_after != 0 {
            len += 1;
        }
        if self.oldest_seq != 0 {
            len += 1;
        }
        if self.latest_seq != 0 {
            len += 1;
        }
        if self.has_more {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.UpstreamEventPage", len)?;
        if !self.events.is_empty() {
            struct_ser.serialize_field("events", &self.events)?;
        }
        if !self.feed_id.is_empty() {
            struct_ser.serialize_field("feed_id", &self.feed_id)?;
        }
        if self.next_after != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("next_after", ToString::to_string(&self.next_after).as_str())?;
        }
        if self.oldest_seq != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("oldest_seq", ToString::to_string(&self.oldest_seq).as_str())?;
        }
        if self.latest_seq != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("latest_seq", ToString::to_string(&self.latest_seq).as_str())?;
        }
        if self.has_more {
            struct_ser.serialize_field("has_more", &self.has_more)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UpstreamEventPage {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "events",
            "feed_id",
            "feedId",
            "next_after",
            "nextAfter",
            "oldest_seq",
            "oldestSeq",
            "latest_seq",
            "latestSeq",
            "has_more",
            "hasMore",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Events,
            FeedId,
            NextAfter,
            OldestSeq,
            LatestSeq,
            HasMore,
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
                            "feedId" | "feed_id" => Ok(GeneratedField::FeedId),
                            "nextAfter" | "next_after" => Ok(GeneratedField::NextAfter),
                            "oldestSeq" | "oldest_seq" => Ok(GeneratedField::OldestSeq),
                            "latestSeq" | "latest_seq" => Ok(GeneratedField::LatestSeq),
                            "hasMore" | "has_more" => Ok(GeneratedField::HasMore),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UpstreamEventPage;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.UpstreamEventPage")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UpstreamEventPage, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut events__ = None;
                let mut feed_id__ = None;
                let mut next_after__ = None;
                let mut oldest_seq__ = None;
                let mut latest_seq__ = None;
                let mut has_more__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Events => {
                            if events__.is_some() {
                                return Err(serde::de::Error::duplicate_field("events"));
                            }
                            events__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FeedId => {
                            if feed_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("feedId"));
                            }
                            feed_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NextAfter => {
                            if next_after__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nextAfter"));
                            }
                            next_after__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::OldestSeq => {
                            if oldest_seq__.is_some() {
                                return Err(serde::de::Error::duplicate_field("oldestSeq"));
                            }
                            oldest_seq__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::LatestSeq => {
                            if latest_seq__.is_some() {
                                return Err(serde::de::Error::duplicate_field("latestSeq"));
                            }
                            latest_seq__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::HasMore => {
                            if has_more__.is_some() {
                                return Err(serde::de::Error::duplicate_field("hasMore"));
                            }
                            has_more__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UpstreamEventPage {
                    events: events__.unwrap_or_default(),
                    feed_id: feed_id__.unwrap_or_default(),
                    next_after: next_after__.unwrap_or_default(),
                    oldest_seq: oldest_seq__.unwrap_or_default(),
                    latest_seq: latest_seq__.unwrap_or_default(),
                    has_more: has_more__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.UpstreamEventPage", FIELDS, GeneratedVisitor)
    }
}
