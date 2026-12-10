use base64::{Engine as _, engine::general_purpose::STANDARD};
use futures_util::TryStreamExt;
use serde_json::{Value as Json, json};
use sqlx::mysql::{MySqlArguments, MySqlConnection, MySqlRow};
use sqlx::{Column as _, Executor, Row, SqlSafeStr, Statement, TypeInfo, ValueRef};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use super::{errors, sql};
use crate::{ExecutionSink, model::*};

pub(crate) fn columns(cols: &[sqlx::mysql::MySqlColumn]) -> Vec<Column> {
    cols.iter()
        .map(|c| Column::new(c.name(), c.type_info().name()))
        .collect()
}

/// SQLx 将二进制零日期视作 NULL；直接解码原始字节以区分协议 NULL。
pub(crate) fn mysql_value_is_null(row: &MySqlRow, index: usize) -> Result<bool> {
    let raw = row.try_get_raw(index)?;
    if matches!(
        row.columns()[index].type_info().name(),
        "DATE" | "DATETIME" | "TIMESTAMP"
    ) {
        return match <&[u8] as sqlx::Decode<sqlx::MySql>>::decode(raw) {
            Ok(bytes) => {
                // 二进制协议将完整零日期编码为单字节 0；部分零日期不能交给 time。
                let binary_zero = bytes == [0]
                    || (matches!(bytes.first(), Some(4 | 7 | 11))
                        && bytes.len() >= 5
                        && (bytes[1..3] == [0, 0] || bytes[3] == 0 || bytes[4] == 0));
                let text_zero = bytes.len() >= 10
                    && bytes[0].is_ascii_digit()
                    && (bytes.starts_with(b"0000-")
                        || &bytes[5..7] == b"00"
                        || &bytes[8..10] == b"00");
                if binary_zero || text_zero {
                    Err(AppError::new(
                        "unsupported_type",
                        "MySQL 零日期无法无损表示，拒绝读取",
                    ))
                } else {
                    Ok(false)
                }
            }
            Err(error) if error.is::<sqlx::error::UnexpectedNullError>() => Ok(true),
            Err(error) => Err(AppError::new("database", error.to_string())),
        };
    }
    Ok(raw.is_null())
}

// 与原有日期时间字符串保持一致：整数秒不带小数，毫秒用三位，其余微秒用六位。
pub(crate) fn datetime_text(value: time::PrimitiveDateTime) -> String {
    let micros = value.microsecond();
    let base = format!(
        "{} {:02}:{:02}:{:02}",
        value.date(),
        value.hour(),
        value.minute(),
        value.second()
    );
    if micros == 0 {
        base
    } else if micros.is_multiple_of(1_000) {
        format!("{base}.{:03}", micros / 1_000)
    } else {
        format!("{base}.{micros:06}")
    }
}

// 按原生类型解码：大整数和 DECIMAL 用字符串保留精度，二进制用 Base64
// 可逆传递；未知类型显式报错，不能退回可能有损的显示文本。
pub(crate) fn decode_row(row: &MySqlRow) -> Result<Vec<Value>> {
    row.columns()
        .iter()
        .enumerate()
        .map(|(i, col)| {
            if mysql_value_is_null(row, i)? {
                return Ok(Value::Null);
            }
            let ty = col.type_info().name();
            let value = match ty {
                "BOOLEAN" | "TINYINT" => {
                    Value::Integer(row.try_get_unchecked::<i8, _>(i)?.to_string())
                }
                "SMALLINT" => Value::Integer(row.try_get_unchecked::<i16, _>(i)?.to_string()),
                "INT" | "MEDIUMINT" => {
                    Value::Integer(row.try_get_unchecked::<i32, _>(i)?.to_string())
                }
                "BIGINT" => Value::Integer(row.try_get_unchecked::<i64, _>(i)?.to_string()),
                "TINYINT UNSIGNED" => {
                    Value::Unsigned(row.try_get_unchecked::<u8, _>(i)?.to_string())
                }
                "SMALLINT UNSIGNED" | "YEAR" => {
                    Value::Unsigned(row.try_get_unchecked::<u16, _>(i)?.to_string())
                }
                "INT UNSIGNED" | "MEDIUMINT UNSIGNED" => {
                    Value::Unsigned(row.try_get_unchecked::<u32, _>(i)?.to_string())
                }
                "BIGINT UNSIGNED" => {
                    Value::Unsigned(row.try_get_unchecked::<u64, _>(i)?.to_string())
                }
                "DECIMAL" => Value::Decimal(
                    row.try_get_unchecked::<bigdecimal::BigDecimal, _>(i)?
                        .to_string(),
                ),
                "FLOAT" => Value::Float(row.try_get_unchecked::<f32, _>(i)?.to_string()),
                "DOUBLE" => Value::Float(row.try_get_unchecked::<f64, _>(i)?.to_string()),
                "DATE" => Value::Date(row.try_get_unchecked::<time::Date, _>(i)?.to_string()),
                "DATETIME" | "TIMESTAMP" => Value::DateTime(datetime_text(
                    row.try_get_unchecked::<time::PrimitiveDateTime, _>(i)?,
                )),
                "TIME" => Value::Time(
                    row.try_get_unchecked::<sqlx::mysql::types::MySqlTime, _>(i)?
                        .to_string(),
                ),
                "JSON" => Value::Json(row.try_get_unchecked::<Json, _>(i)?),
                "BINARY" | "VARBINARY" | "TINYBLOB" | "BLOB" | "MEDIUMBLOB" | "LONGBLOB"
                | "BIT" | "GEOMETRY" => {
                    Value::Bytes(STANDARD.encode(row.try_get_unchecked::<Vec<u8>, _>(i)?))
                }
                "CHAR" | "VARCHAR" | "TINYTEXT" | "TEXT" | "MEDIUMTEXT" | "LONGTEXT" | "ENUM"
                | "SET" => Value::Text(row.try_get_unchecked::<String, _>(i)?),
                _ => {
                    return Err(AppError::new(
                        "unsupported_type",
                        format!("不支持无损读取 MySQL 类型 {ty}"),
                    ));
                }
            };
            Ok(value)
        })
        .collect()
}

pub(super) async fn execute_statement(
    conn: &mut MySqlConnection,
    text: &str,
    sink: &ExecutionSink,
    cancel: &CancellationToken,
    may_write: bool,
    batch_size: usize,
    parameters: &[Json],
) -> Result<(Vec<Uuid>, u64)> {
    // 普通语句的 prepare 元数据用于保留空结果的列；prepare 失败时仍执行。
    // CALL／EXECUTE 的结果由运行时决定，SQLx 不暴露空动态结果元数据，
    // 且边界事件也可能是命令 OK 包，不能据此伪造列或断言存在结果集。
    let dynamic = sql::is_dynamic(text);
    let diagnostic = sql::is_diagnostic(text);
    if diagnostic && !parameters.is_empty() {
        return Err(AppError::invalid("诊断语句不支持绑定参数"));
    }
    // 可能写入的语句只有读完整个流才知道服务端已结束，包括视图内函数。
    let local_error = |mut error: AppError| {
        error.details["result_stream_incomplete"] = json!(true);
        if may_write {
            AppError::unknown(format!(
                "语句结果未读完，写入结果无法确认: {}",
                error.message
            ))
            .with_details(json!({"local_error": error, "result_stream_incomplete": true}))
        } else {
            error
        }
    };
    let initial = if diagnostic {
        None
    } else {
        conn.prepare(sqlx::AssertSqlSafe(text).into_sql_str())
            .await
            .ok()
            .map(|stmt| columns(stmt.columns()))
    };
    let mut args = MySqlArguments::default();
    for value in parameters {
        super::catalog::add_filter_arg(&mut args, value)?;
    }
    #[allow(deprecated)]
    let mut stream = if parameters.is_empty() {
        sqlx::raw_sql(sqlx::AssertSqlSafe(text.to_owned())).fetch_many(&mut *conn)
    } else {
        sqlx::query_with(sqlx::AssertSqlSafe(text), args).fetch_many(&mut *conn)
    };
    let mut results = Vec::new();
    let mut id = None;
    let mut pending = if dynamic { None } else { initial };
    let mut rows = Vec::with_capacity(batch_size);
    let mut count = 0u64;
    let mut retaining = true;
    let mut limited = false;
    let mut affected = 0u64;
    let mut drain_deadline = None;
    loop {
        let next = if let Some(deadline) = drain_deadline {
            match tokio::time::timeout_at(deadline, stream.try_next()).await {
                Ok(item) => item,
                Err(_) => {
                    return Err(AppError::unknown("停止展示后写入未在期限内结束")
                        .with_details(json!({"result_stream_incomplete":true})));
                }
            }
        } else {
            stream.try_next().await
        };
        let item = match next {
            Ok(Some(item)) => item,
            Ok(None) => break,
            Err(error) => {
                let mut error = errors::mysql_error(error);
                let mut details = match error.details.as_ref() {
                    Json::Object(map) => map.clone(),
                    _ => serde_json::Map::new(),
                };
                details.insert("current_affected_rows".into(), json!(affected));
                details.insert("current_results".into(), json!(results));
                error.details = Box::new(Json::Object(details));
                return Err(error);
            }
        };
        match item {
            sqlx::Either::Right(row) => {
                if retaining && id.is_none() {
                    let meta = pending
                        .take()
                        .filter(|m| !m.is_empty())
                        .unwrap_or_else(|| columns(row.columns()));
                    let result = sink.start(meta, "rows").await.map_err(local_error)?;
                    sink.store
                        .update_result_summary(
                            result,
                            json!({"retrieval_mode":"single_execution_stream","has_more":true}),
                        )
                        .await
                        .map_err(local_error)?;
                    results.push(result);
                    id = Some(result);
                }
                if retaining {
                    rows.push(decode_row(&row).map_err(local_error)?);
                    if rows.len() == batch_size {
                        match sink.append(id.unwrap(), std::mem::take(&mut rows)).await {
                            Ok(()) => {
                                count += batch_size as u64;
                                retaining = sink
                                    .wait_demand(id.unwrap(), count, cancel)
                                    .await
                                    .map_err(local_error)?;
                            }
                            Err(error)
                                if error.code == "resource_limit" || error.code == "not_found" =>
                            {
                                limited |= error.code == "resource_limit";
                                retaining = false;
                            }
                            Err(error) => return Err(local_error(error)),
                        }
                        if !retaining && !may_write {
                            return Err(local_error(if limited {
                                AppError::new("resource_limit", "结果达到内存上限")
                            } else {
                                AppError::cancelled()
                            }));
                        }
                        if !retaining && may_write && drain_deadline.is_none() {
                            drain_deadline = Some(
                                tokio::time::Instant::now() + std::time::Duration::from_secs(30),
                            );
                        }
                    }
                }
            }
            sqlx::Either::Left(done) => {
                affected = affected.saturating_add(done.rows_affected());
                if retaining && id.is_none() && pending.as_ref().is_some_and(|c| !c.is_empty()) {
                    let result = sink
                        .start(pending.take().unwrap(), "rows")
                        .await
                        .map_err(local_error)?;
                    results.push(result);
                    id = Some(result);
                }
                if retaining && id.is_none() && (dynamic || diagnostic) {
                    let result = sink
                        .start(Vec::new(), "columns_unknown")
                        .await
                        .map_err(local_error)?;
                    results.push(result);
                    let reason = if diagnostic {
                        "driver_does_not_expose_empty_diagnostic_result_metadata"
                    } else {
                        "driver_does_not_expose_empty_dynamic_result_metadata"
                    };
                    sink.finish(result, json!({"columns_known":false,"result_set_presence":"unknown","reason":reason})).await.map_err(local_error)?;
                }
                if let Some(result) = id.take() {
                    if retaining && !rows.is_empty() {
                        let batch = std::mem::take(&mut rows);
                        let len = batch.len() as u64;
                        match sink.append(result, batch).await {
                            Ok(()) => count += len,
                            Err(error)
                                if error.code == "resource_limit" || error.code == "not_found" =>
                            {
                                limited |= error.code == "resource_limit";
                                retaining = false;
                            }
                            Err(error) => return Err(local_error(error)),
                        }
                    }
                    if limited {
                        count = sink
                            .store
                            .result_meta(result)
                            .await
                            .map(|meta| meta.row_count)
                            .unwrap_or(count);
                    }
                    if let Err(error) = sink.finish(result, json!({"row_count":count,"retrieval_mode":"single_execution_stream","has_more":false,"resource_limited":limited,"retained_prefix":!retaining})).await
                        && error.code != "not_found" { return Err(local_error(error)); }
                    if !retaining && may_write && drain_deadline.is_none() {
                        drain_deadline =
                            Some(tokio::time::Instant::now() + std::time::Duration::from_secs(30));
                    }
                    count = 0;
                }
                pending = None;
            }
        }
    }
    if let Some(result) = id {
        if retaining && !rows.is_empty() {
            let len = rows.len() as u64;
            match sink.append(result, rows).await {
                Ok(()) => count += len,
                Err(error) if error.code == "resource_limit" || error.code == "not_found" => {
                    limited |= error.code == "resource_limit";
                    retaining = false;
                }
                Err(error) => return Err(local_error(error)),
            }
        }
        if limited {
            count = sink
                .store
                .result_meta(result)
                .await
                .map(|meta| meta.row_count)
                .unwrap_or(count);
        }
        if let Err(error) = sink.finish(result, json!({"row_count":count,"retrieval_mode":"single_execution_stream","has_more":false,"resource_limited":limited,"retained_prefix":!retaining})).await
            && error.code != "not_found" { return Err(local_error(error)); }
    }
    Ok((results, affected))
}

#[cfg(test)]
mod tests {
    use super::datetime_text;

    #[test]
    fn datetime_text_preserves_fraction_precision() {
        let date = time::Date::from_calendar_date(2024, time::Month::February, 29).unwrap();
        for (micros, expected) in [
            (0, "2024-02-29 12:34:56"),
            (120_000, "2024-02-29 12:34:56.120"),
            (120_001, "2024-02-29 12:34:56.120001"),
            (1, "2024-02-29 12:34:56.000001"),
        ] {
            assert_eq!(
                datetime_text(date.with_hms_micro(12, 34, 56, micros).unwrap()),
                expected
            );
        }
    }
}
