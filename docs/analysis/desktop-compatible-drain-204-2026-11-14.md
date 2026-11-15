# Experimental production-drain GUI custody, .204

Отдельно от первого GUI Main33: experiment/desktop-compatible-drain-204.
Original GUI driver конвертируется в quiescence до production drain admission;
после ACK исходный fresh DrainPermit и та же quiescence переходят в обычный
физически проверяемый drain driver. Failure сохраняет GUI ресурсы в actor;
unsupported candidate/observed decision не создают новую permission.
MSVC all-target Clippy passed, early-denial reader2 tests passed. Native positive
production admission ещё не проверена; не сливать как готовую capability.

Фактический Main33 намеренно использует isolated v13 и отдельно проверяет
production refusal. Его позитивный путь не требует этих изменений. Поэтому
сначала довести GUI→replacement→activation через существующий Main33, сохранив
v19 refusal и immutable decision guards. Затем вернуться к этой проводке при
включении настоящего production startup/admission. Public install остаётся off.
