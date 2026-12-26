use prost::Message;
use prost_reflect::DescriptorPool;
use prost_types::{
    DescriptorProto, FileDescriptorProto, FileDescriptorSet, MethodDescriptorProto,
    ServiceDescriptorProto,
};

fn file(name: &str, imports: &[&str], public: &[i32]) -> FileDescriptorProto {
    FileDescriptorProto {
        name: Some(name.into()),
        dependency: imports.iter().map(|s| s.to_string()).collect(),
        public_dependency: public.to_vec(),
        ..Default::default()
    }
}

#[test]
fn reject_cycles_and_roll_back() {
    let mut pool = DescriptorPool::new();
    pool.add_file_descriptor_proto(file("base", &[], &[]))
        .unwrap();
    for files in [
        vec![file("a", &["a"], &[0])],
        vec![file("a", &["b"], &[0]), file("b", &["a"], &[0])],
        vec![file("a", &["b"], &[]), file("b", &["a"], &[0])],
        vec![file("a", &["b"], &[]), file("b", &["a"], &[])],
    ] {
        let bytes = FileDescriptorSet { file: files }.encode_to_vec();
        let error = pool
            .decode_file_descriptor_set(bytes.as_slice())
            .unwrap_err();
        assert!(error.to_string().contains("import cycle"));
        assert_eq!(pool.files().count(), 1);
        assert!(pool.get_file_by_name("base").is_some());
    }
    pool.add_file_descriptor_proto(file("a", &["base"], &[]))
        .unwrap();
}

#[test]
fn public_visibility_across_batches() {
    let mut d = file("d", &[], &[]);
    d.message_type.push(DescriptorProto {
        name: Some("Payload".into()),
        ..Default::default()
    });
    let mut a = file("a", &["b"], &[]);
    a.service.push(ServiceDescriptorProto {
        name: Some("Echo".into()),
        method: vec![MethodDescriptorProto {
            name: Some("Call".into()),
            input_type: Some(".Payload".into()),
            output_type: Some(".Payload".into()),
            ..Default::default()
        }],
        ..Default::default()
    });
    for public in [false, true] {
        let mut pool = DescriptorPool::new();
        pool.add_file_descriptor_protos([
            file("c", &["d"], if public { &[0] } else { &[] }),
            d.clone(),
        ])
        .unwrap();
        let result = pool.add_file_descriptor_protos([a.clone(), file("b", &["c"], &[0])]);
        assert_eq!(result.is_ok(), public);
    }
}

#[test]
fn deep_cycle() {
    let files = (0..20_000).map(|i| file(&i.to_string(), &[&((i + 1) % 20_000).to_string()], &[0]));
    let error = DescriptorPool::new()
        .add_file_descriptor_protos(files)
        .unwrap_err();
    assert!(error.to_string().contains("import cycle"));
}

#[test]
fn shared_public_imports() {
    let mut files = Vec::new();
    for i in 0..40 {
        let mut next = file(&i.to_string(), &[], &[]);
        next.dependency = (0..i).map(|j| j.to_string()).collect();
        next.public_dependency = (0..i).collect();
        files.push(next);
    }
    DescriptorPool::new()
        .add_file_descriptor_protos(files)
        .unwrap();
}
