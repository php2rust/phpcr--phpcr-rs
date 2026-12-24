<?php
// Records what phpcr/phpcr's classes answer for tests/vectors.rs:
// PropertyType, OnParentVersionAction, the parents of the exceptions and
// the constants of the interfaces.

require __DIR__.'/lib/typed.php';

const SOURCE = '/work/upstream/phpcr/phpcr/src/';

spl_autoload_register(static function (string $class): void {
    $file = SOURCE.str_replace('\\', '/', $class).'.php';
    if (is_file($file)) {
        require $file;
    }
});

use PHPCR\PropertyType;
use PHPCR\Version\OnParentVersionAction;

$out = [];
foreach (range(-1, 14) as $type) {
    $out['property_type_names'][] = [$type, typed_call(static fn () => PropertyType::nameFromValue($type))];
}
foreach (['undefined', 'STRING', 'binary', 'lOnG', 'WeakReference', 'uri', 'URI', '', 'Text', 'Notexisting'] as $name) {
    $out['property_type_values'][] = [$name, typed_call(static fn () => PropertyType::valueFromName($name))];
}
foreach (range(-1, 8) as $action) {
    $out['action_names'][] = [$action, typed_call(static fn () => OnParentVersionAction::nameFromValue($action))];
}
foreach (['COPY', 'copy', 'ABORT', '', 'something'] as $name) {
    $out['action_values'][] = [$name, typed_call(static fn () => OnParentVersionAction::valueFromName($name))];
}

$values = [
    '', 'test', '123', '2010-03-17', '2010-03-17T16:05:13', '-2010-03-17T16:05:13', '+2010-03-17T16:05:13',
    '2010-03-17T16:05:13Z', '2010-03-17T16:05:13.123Z', '2010-03-17T16:05:13.123+02:00', '2010-03-17T24:05:13',
    '2010-03-17T16:60:13', '2010-03-17T16:05:60', '2010-13-17T16:05:13', '2010-02-31T16:05:13', '2010-03-32T16:05:13',
    '2010-03-17T16:05:13 but this is not date', '2010-03-17 16:05:13', ' 2010-03-17T16:05:13', "2010-03-17T16:05:13\n",
    '2010-03-17T16:05:1', '2010-03-17t16:05:13', '2010-03-17T16:05:13Europe/Paris',
    '2010-03-17T16:05:13 +1 day', '2010-03-17T16:05:13 CEST', '2010-03-17T16:05:13 last monday', '2010-03-17T16:05:13é',
    "2010-03-17T16:05:13\u{a0}CET", "2010-03-17T16:05:13\u{202f}CET", '2010-03-17T16:05:13 foo', '2010-00-17T16:05:13', '2010-03-00T16:05:13',
    0, -5, 1.5, \NAN, true, false, null, [], ['a'],
    ['a' => 1, 5 => null, "it's" => [true, 1.0, 'x\\y'], 'n' => \PHP_INT_MIN, 'z' => "a\0b"],
    new stdClass(),
];
foreach ($values as $value) {
    $out['determine_type'][] = [typed_value($value), typed_call(static fn () => PropertyType::determineType($value))];
}

$files = new RecursiveIteratorIterator(new RecursiveDirectoryIterator(SOURCE, FilesystemIterator::SKIP_DOTS));
$classes = [];
foreach ($files as $file) {
    $classes[] = str_replace('/', '\\', substr($file->getPathname(), strlen(SOURCE), -4));
}
sort($classes);
$classes = array_filter($classes, static fn (string $class) => str_starts_with($class, 'PHPCR\\'));
foreach ($classes as $class) {
    $reflection = new ReflectionClass($class);
    if ($reflection->isSubclassOf(Throwable::class)) {
        $out['exceptions'][$class] = array_values(class_parents($class));
    }
    foreach ($reflection->getReflectionConstants() as $constant) {
        if ($constant->getDeclaringClass()->name === $class) {
            $out['constants'][$class][$constant->name] = $constant->getValue();
        }
    }
}

echo json_encode($out, \JSON_THROW_ON_ERROR | \JSON_UNESCAPED_SLASHES | \JSON_PRETTY_PRINT);
