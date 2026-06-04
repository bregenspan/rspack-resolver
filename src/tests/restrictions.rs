//! <https://github.com/webpack/enhanced-resolve/blob/main/test/restrictions.test.js>

use std::sync::Arc;

use regex::Regex;

use crate::{ResolveError, ResolveOptions, Resolver, Restriction};

#[tokio::test]
async fn should_respect_regexp_restriction() {
  let f = super::fixture().join("restrictions");

  let re = Regex::new(r"\.(sass|scss|css)$").unwrap();
  let resolver1 = Resolver::new(ResolveOptions {
    extensions: vec![".js".into()],
    restrictions: vec![Restriction::Fn(Arc::new(move |path| {
      path.as_os_str().to_str().map_or(false, |s| re.is_match(s))
    }))],
    ..ResolveOptions::default()
  });

  let resolution = resolver1.resolve(&f, "pck1").await.map(|r| r.full_path());
  assert_eq!(resolution, Err(ResolveError::NotFound("pck1".to_string())));
}

#[tokio::test]
async fn should_try_to_find_alternative_1() {
  let f = super::fixture().join("restrictions");

  let re = Regex::new(r"\.(sass|scss|css)$").unwrap();
  let resolver1 = Resolver::new(ResolveOptions {
    extensions: vec![".js".into(), ".css".into()],
    main_files: vec!["index".into()],
    restrictions: vec![Restriction::Fn(Arc::new(move |path| {
      path.as_os_str().to_str().map_or(false, |s| re.is_match(s))
    }))],
    ..ResolveOptions::default()
  });

  let resolution = resolver1.resolve(&f, "pck1").await.map(|r| r.full_path());
  assert_eq!(resolution, Ok(f.join("node_modules/pck1/index.css")));
}

#[tokio::test]
async fn should_respect_string_restriction() {
  let fixture = super::fixture();
  let f = fixture.join("restrictions");

  let resolver = Resolver::new(ResolveOptions {
    extensions: vec![".js".into()],
    restrictions: vec![Restriction::Path(f.clone())],
    ..ResolveOptions::default()
  });

  let resolution = resolver.resolve(&f, "pck2").await;
  assert_eq!(resolution, Err(ResolveError::NotFound("pck2".to_string())));
}

#[tokio::test]
async fn should_try_to_find_alternative_2() {
  let f = super::fixture().join("restrictions");

  let re = Regex::new(r"\.(sass|scss|css)$").unwrap();
  let resolver1 = Resolver::new(ResolveOptions {
    extensions: vec![".js".into(), ".css".into()],
    main_fields: vec!["main".into(), "style".into()],
    restrictions: vec![Restriction::Fn(Arc::new(move |path| {
      path.as_os_str().to_str().map_or(false, |s| re.is_match(s))
    }))],
    ..ResolveOptions::default()
  });

  let resolution = resolver1.resolve(&f, "pck2").await.map(|r| r.full_path());
  assert_eq!(resolution, Ok(f.join("node_modules/pck2/index.css")));
}

#[tokio::test]
async fn should_try_to_find_alternative_3() {
  let f = super::fixture().join("restrictions");

  let re = Regex::new(r"\.(sass|scss|css)$").unwrap();
  let resolver1 = Resolver::new(ResolveOptions {
    extensions: vec![".js".into()],
    main_fields: vec!["main".into(), "module".into(), "style".into()],
    restrictions: vec![Restriction::Fn(Arc::new(move |path| {
      path.as_os_str().to_str().map_or(false, |s| re.is_match(s))
    }))],
    ..ResolveOptions::default()
  });

  let resolution = resolver1.resolve(&f, "pck2").await.map(|r| r.full_path());
  assert_eq!(resolution, Ok(f.join("node_modules/pck2/index.css")));
}

#[tokio::test]
async fn should_try_to_find_alternative_4() {
  let f = super::fixture().join("restrictions");

  let re = Regex::new(r"\.(sass|scss|css)$").unwrap();
  let resolver1 = Resolver::new(ResolveOptions {
    extensions: vec![".css".into()],
    main_fields: vec!["main".into()],
    extension_alias: vec![(".js".into(), vec![".js".into(), ".jsx".into()])],
    restrictions: vec![Restriction::Fn(Arc::new(move |path| {
      path.as_os_str().to_str().map_or(false, |s| re.is_match(s))
    }))],
    ..ResolveOptions::default()
  });

  let resolution = resolver1.resolve(&f, "pck2").await.map(|r| r.full_path());
  assert_eq!(resolution, Ok(f.join("node_modules/pck2/index.css")));
}

// This test highlights correct behavior for fallback to the subsequent entry in the
// `modules` list after the first entry resolves a module that doesn't match
// the restrictions regex. This only works because the "main-pck" fixture doesn't
// have an "exports" field in its package.json.
#[tokio::test]
async fn should_fall_back_when_a_non_exports_target_fails_a_regexp_restriction() {
  let f = super::fixture().join("restrictions");
  let build_modules = f.join("build/node_modules");

  let re = Regex::new(r"[\\/]build[\\/]node_modules[\\/]").unwrap();
  let resolver = Resolver::new(ResolveOptions {
    modules: vec!["node_modules".into(), build_modules.to_string_lossy().into_owned()],
    restrictions: vec![Restriction::Fn(Arc::new(move |path| {
      path.as_os_str().to_str().map_or(false, |s| re.is_match(s))
    }))],
    ..ResolveOptions::default()
  });

  let resolution = resolver.resolve(&f, "main-pck").await.map(|r| r.full_path());
  assert_eq!(resolution, Ok(f.join("build/node_modules/main-pck/lib/index.js")));
}

// This test currently fails. It's almost the same as the previous case, but the
// module we're trying to resolve has an "exports" field in its package.json.
// An error is thrown when it doesn't match the restrictions, which prevents correct fallback
// to the next "modules" entry.
#[tokio::test]
async fn should_fall_back_when_exports_target_fails_a_regexp_restriction() {
  let f = super::fixture().join("restrictions");
  let build_modules = f.join("build/node_modules");

  let re = Regex::new(r"[\\/]build[\\/]node_modules[\\/]").unwrap();
  let resolver = Resolver::new(ResolveOptions {
    modules: vec!["node_modules".into(), build_modules.to_string_lossy().into_owned()],
    restrictions: vec![Restriction::Fn(Arc::new(move |path| {
      path.as_os_str().to_str().map_or(false, |s| re.is_match(s))
    }))],
    ..ResolveOptions::default()
  });

  let resolution = resolver.resolve(&f, "exports-pck").await.map(|r| r.full_path());
  assert_eq!(resolution, Ok(f.join("build/node_modules/exports-pck/lib/index.js")));
}

#[tokio::test]
async fn should_resolve_exports_target_when_restrictions_are_not_configured() {
  let f = super::fixture().join("restrictions");

  let resolver = Resolver::new(ResolveOptions {
    modules: vec!["node_modules".into()],
    ..ResolveOptions::default()
  });

  let resolution = resolver.resolve(&f, "exports-pck").await.map(|r| r.full_path());
  assert_eq!(resolution, Ok(f.join("node_modules/exports-pck/lib/index.js")));
}

#[tokio::test]
async fn should_still_throw_when_exports_target_has_no_in_restriction_fallback() {
  let f = super::fixture().join("restrictions");

  let resolver = Resolver::new(ResolveOptions {
    modules: vec!["node_modules".into()],
    restrictions: vec![Restriction::Path(f.join("build/node_modules"))],
    ..ResolveOptions::default()
  });

  let resolution = resolver.resolve(&f, "exports-pck").await.map(|r| r.full_path());
  assert_eq!(resolution, Err(ResolveError::NotFound("exports-pck".to_string())));
}
