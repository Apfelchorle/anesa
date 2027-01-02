//! Android keeps its trusted certificates behind Java APIs, so the TLS verifier that reqwest
//! uses needs the app context before the first HTTPS request. `MainActivity` calls this first.

use jni::errors::ThrowRuntimeExAndDefault;
use jni::objects::JObject;
use jni::EnvUnowned;

#[no_mangle]
pub extern "system" fn Java_com_github_apfelchorle_anesa_MainActivity_initTls<'caller>(
    mut env: EnvUnowned<'caller>,
    _activity: JObject<'caller>,
    context: JObject<'caller>,
) {
    env.with_env(|env| rustls_platform_verifier::android::init_with_env(env, context))
        .resolve::<ThrowRuntimeExAndDefault>();
}
