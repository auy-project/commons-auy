/// Renderiza um envelope canônico em `compile_error!`.
///
/// A macro é a forma de levar uma falha de contrato para o tempo de compilação quando o valor já
/// é conhecido no código-fonte. Nenhum argumento é capturado por `Debug` e nenhum valor é lido
/// do ambiente.
#[macro_export]
macro_rules! diag_compile_error {
    ($code:literal, $message:literal, $reproduce:literal, $hint:literal) => {
        ::core::compile_error!(concat!(
            "diagnostic: code=",
            $code,
            " | message=",
            $message,
            " | reproduce=",
            $reproduce,
            " | hint=",
            $hint
        ));
    };
}
