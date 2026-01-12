//! # HTIP v1 Opcodes - The 11 operations that define the entire web rendering protocol.

use serde::{Deserialize, Serialize};
use crate::codec::{BinaryDecoder, BinaryEncoder};
use crate::Result;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OpcodeV1 {
    TemplateDef = 0x01, Instantiate = 0x02, PatchText = 0x03, PatchAttr = 0x04,
    PatchClassToggle = 0x05, AttachEvent = 0x06, RemoveNode = 0x07, BatchStart = 0x08,
    BatchCommit = 0x09, SetProperty = 0x0A, AppendChild = 0x0B,
}

impl OpcodeV1 {
    pub fn from_u8(b: u8) -> Option<Self> {
        match b {
            0x01 => Some(Self::TemplateDef), 0x02 => Some(Self::Instantiate),
            0x03 => Some(Self::PatchText), 0x04 => Some(Self::PatchAttr),
            0x05 => Some(Self::PatchClassToggle), 0x06 => Some(Self::AttachEvent),
            0x07 => Some(Self::RemoveNode), 0x08 => Some(Self::BatchStart),
            0x09 => Some(Self::BatchCommit), 0x0A => Some(Self::SetProperty),
            0x0B => Some(Self::AppendChild), _ => None,
        }
    }
    pub fn to_u8(self) -> u8 { self as u8 }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateDef { pub id: u16, pub html_string_id: u32, pub bindings: Vec<Binding> }

impl TemplateDef {
    pub fn encode(&self, e: &mut BinaryEncoder) {
        e.write_u16(self.id); e.write_u32(self.html_string_id);
        e.write_u32(self.bindings.len() as u32);
        for b in &self.bindings { b.encode(e); }
    }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> {
        let id = d.read_u16()?; let html_string_id = d.read_u32()?;
        let n = d.read_u32()? as usize;
        let mut bindings = Vec::with_capacity(n);
        for _ in 0..n { bindings.push(Binding::decode(d)?); }
        Ok(Self { id, html_string_id, bindings })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Binding { pub slot_id: u16, pub binding_type: BindingType, pub path: Vec<u8> }

impl Binding {
    pub fn encode(&self, e: &mut BinaryEncoder) {
        e.write_u16(self.slot_id); self.binding_type.encode(e); e.write_u8_array(&self.path);
    }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> {
        Ok(Self { slot_id: d.read_u16()?, binding_type: BindingType::decode(d)?, path: d.read_u8_array()? })
    }
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BindingType { Text, Attribute { attr_name_id: u32 }, Property { prop_name_id: u32 }, Event { event_type_id: u32 }, Class }

impl BindingType {
    pub fn encode(&self, e: &mut BinaryEncoder) {
        match self {
            Self::Text => e.write_u8(0), Self::Class => e.write_u8(4),
            Self::Attribute { attr_name_id } => { e.write_u8(1); e.write_u32(*attr_name_id); }
            Self::Property { prop_name_id } => { e.write_u8(2); e.write_u32(*prop_name_id); }
            Self::Event { event_type_id } => { e.write_u8(3); e.write_u32(*event_type_id); }
        }
    }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> {
        match d.read_u8()? {
            0 => Ok(Self::Text), 4 => Ok(Self::Class),
            1 => Ok(Self::Attribute { attr_name_id: d.read_u32()? }),
            2 => Ok(Self::Property { prop_name_id: d.read_u32()? }),
            3 => Ok(Self::Event { event_type_id: d.read_u32()? }),
            v => Err(crate::DxBinaryError::InvalidOpcode(v)),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Instantiate { pub instance_id: u32, pub template_id: u16, pub parent_id: u32 }
impl Instantiate {
    pub fn encode(&self, e: &mut BinaryEncoder) { e.write_u32(self.instance_id); e.write_u16(self.template_id); e.write_u32(self.parent_id); }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> { Ok(Self { instance_id: d.read_u32()?, template_id: d.read_u16()?, parent_id: d.read_u32()? }) }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchText { pub instance_id: u32, pub slot_id: u16, pub string_id: u32 }
impl PatchText {
    pub fn encode(&self, e: &mut BinaryEncoder) { e.write_u32(self.instance_id); e.write_u16(self.slot_id); e.write_u32(self.string_id); }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> { Ok(Self { instance_id: d.read_u32()?, slot_id: d.read_u16()?, string_id: d.read_u32()? }) }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchAttr { pub instance_id: u32, pub slot_id: u16, pub attr_name_id: u32, pub value_id: u32 }
impl PatchAttr {
    pub fn encode(&self, e: &mut BinaryEncoder) { e.write_u32(self.instance_id); e.write_u16(self.slot_id); e.write_u32(self.attr_name_id); e.write_u32(self.value_id); }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> { Ok(Self { instance_id: d.read_u32()?, slot_id: d.read_u16()?, attr_name_id: d.read_u32()?, value_id: d.read_u32()? }) }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchClassToggle { pub instance_id: u32, pub class_name_id: u32, pub enabled: bool }
impl PatchClassToggle {
    pub fn encode(&self, e: &mut BinaryEncoder) { e.write_u32(self.instance_id); e.write_u32(self.class_name_id); e.write_bool(self.enabled); }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> { Ok(Self { instance_id: d.read_u32()?, class_name_id: d.read_u32()?, enabled: d.read_bool()? }) }
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttachEvent { pub instance_id: u32, pub event_type_id: u32, pub handler_id: u32 }
impl AttachEvent {
    pub fn encode(&self, e: &mut BinaryEncoder) { e.write_u32(self.instance_id); e.write_u32(self.event_type_id); e.write_u32(self.handler_id); }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> { Ok(Self { instance_id: d.read_u32()?, event_type_id: d.read_u32()?, handler_id: d.read_u32()? }) }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoveNode { pub instance_id: u32 }
impl RemoveNode {
    pub fn encode(&self, e: &mut BinaryEncoder) { e.write_u32(self.instance_id); }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> { Ok(Self { instance_id: d.read_u32()? }) }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchStart { pub batch_id: u32 }
impl BatchStart {
    pub fn encode(&self, e: &mut BinaryEncoder) { e.write_u32(self.batch_id); }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> { Ok(Self { batch_id: d.read_u32()? }) }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchCommit { pub batch_id: u32 }
impl BatchCommit {
    pub fn encode(&self, e: &mut BinaryEncoder) { e.write_u32(self.batch_id); }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> { Ok(Self { batch_id: d.read_u32()? }) }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetProperty { pub instance_id: u32, pub prop_name_id: u32, pub value: PropertyValue }
impl SetProperty {
    pub fn encode(&self, e: &mut BinaryEncoder) { e.write_u32(self.instance_id); e.write_u32(self.prop_name_id); self.value.encode(e); }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> { Ok(Self { instance_id: d.read_u32()?, prop_name_id: d.read_u32()?, value: PropertyValue::decode(d)? }) }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PropertyValue { String(u32), Number(f64), Boolean(bool), Null }
impl PropertyValue {
    pub fn encode(&self, e: &mut BinaryEncoder) {
        match self {
            Self::String(id) => { e.write_u8(0); e.write_u32(*id); }
            Self::Number(n) => { e.write_u8(1); e.write_f64(*n); }
            Self::Boolean(b) => { e.write_u8(2); e.write_bool(*b); }
            Self::Null => e.write_u8(3),
        }
    }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> {
        match d.read_u8()? { 0 => Ok(Self::String(d.read_u32()?)), 1 => Ok(Self::Number(d.read_f64()?)),
            2 => Ok(Self::Boolean(d.read_bool()?)), 3 => Ok(Self::Null), v => Err(crate::DxBinaryError::InvalidOpcode(v)) }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppendChild { pub parent_id: u32, pub child_id: u32 }
impl AppendChild {
    pub fn encode(&self, e: &mut BinaryEncoder) { e.write_u32(self.parent_id); e.write_u32(self.child_id); }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> { Ok(Self { parent_id: d.read_u32()?, child_id: d.read_u32()? }) }
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Operation {
    TemplateDef(TemplateDef), Instantiate(Instantiate), PatchText(PatchText), PatchAttr(PatchAttr),
    PatchClassToggle(PatchClassToggle), AttachEvent(AttachEvent), RemoveNode(RemoveNode),
    BatchStart(BatchStart), BatchCommit(BatchCommit), SetProperty(SetProperty), AppendChild(AppendChild),
}

impl Operation {
    pub fn opcode(&self) -> OpcodeV1 {
        match self {
            Self::TemplateDef(_) => OpcodeV1::TemplateDef, Self::Instantiate(_) => OpcodeV1::Instantiate,
            Self::PatchText(_) => OpcodeV1::PatchText, Self::PatchAttr(_) => OpcodeV1::PatchAttr,
            Self::PatchClassToggle(_) => OpcodeV1::PatchClassToggle, Self::AttachEvent(_) => OpcodeV1::AttachEvent,
            Self::RemoveNode(_) => OpcodeV1::RemoveNode, Self::BatchStart(_) => OpcodeV1::BatchStart,
            Self::BatchCommit(_) => OpcodeV1::BatchCommit, Self::SetProperty(_) => OpcodeV1::SetProperty,
            Self::AppendChild(_) => OpcodeV1::AppendChild,
        }
    }
    pub fn encode(&self, e: &mut BinaryEncoder) {
        e.write_u8(self.opcode().to_u8());
        match self {
            Self::TemplateDef(op) => op.encode(e), Self::Instantiate(op) => op.encode(e),
            Self::PatchText(op) => op.encode(e), Self::PatchAttr(op) => op.encode(e),
            Self::PatchClassToggle(op) => op.encode(e), Self::AttachEvent(op) => op.encode(e),
            Self::RemoveNode(op) => op.encode(e), Self::BatchStart(op) => op.encode(e),
            Self::BatchCommit(op) => op.encode(e), Self::SetProperty(op) => op.encode(e),
            Self::AppendChild(op) => op.encode(e),
        }
    }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> {
        match OpcodeV1::from_u8(d.read_u8()?) {
            Some(OpcodeV1::TemplateDef) => Ok(Self::TemplateDef(TemplateDef::decode(d)?)),
            Some(OpcodeV1::Instantiate) => Ok(Self::Instantiate(Instantiate::decode(d)?)),
            Some(OpcodeV1::PatchText) => Ok(Self::PatchText(PatchText::decode(d)?)),
            Some(OpcodeV1::PatchAttr) => Ok(Self::PatchAttr(PatchAttr::decode(d)?)),
            Some(OpcodeV1::PatchClassToggle) => Ok(Self::PatchClassToggle(PatchClassToggle::decode(d)?)),
            Some(OpcodeV1::AttachEvent) => Ok(Self::AttachEvent(AttachEvent::decode(d)?)),
            Some(OpcodeV1::RemoveNode) => Ok(Self::RemoveNode(RemoveNode::decode(d)?)),
            Some(OpcodeV1::BatchStart) => Ok(Self::BatchStart(BatchStart::decode(d)?)),
            Some(OpcodeV1::BatchCommit) => Ok(Self::BatchCommit(BatchCommit::decode(d)?)),
            Some(OpcodeV1::SetProperty) => Ok(Self::SetProperty(SetProperty::decode(d)?)),
            Some(OpcodeV1::AppendChild) => Ok(Self::AppendChild(AppendChild::decode(d)?)),
            None => Err(crate::DxBinaryError::InvalidOpcode(0)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_opcode_conversion() { for i in 0x01u8..=0x0Bu8 { assert_eq!(OpcodeV1::from_u8(i).unwrap().to_u8(), i); } }
    #[test] fn test_opcode_size() { assert_eq!(std::mem::size_of::<OpcodeV1>(), 1); }
    #[test] fn test_invalid_opcode() { assert!(OpcodeV1::from_u8(0x00).is_none()); assert!(OpcodeV1::from_u8(0xFF).is_none()); }
}
