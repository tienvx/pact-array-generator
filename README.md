# Pact Array Generator Plugin

A Pact plugin for generating random arrays with configurable field types and constraints.

## Features

- Generate arrays with random number of items (configurable min/max)
- Support for multiple field types: number, string, regex, boolean
- Configurable field names
- Random value generation for each field type
- Works with Pact consumer tests and provider verification

## Installation

### Building from source

```bash
# Clone the repository
git clone https://github.com/pact-foundation/pact-array-generator
cd pact-array-generator

# Build the plugin
cargo build --release

# The plugin binary will be in target/release/pact-array-generator-plugin
```

### Using the plugin

The plugin binary should be placed where your Pact implementation can find it, typically in:
- `./pact-array-generator-plugin` (relative to your test directory)
- Or specified via the `PACT_PLUGIN_PATH` environment variable

## Configuration

The plugin accepts a configuration object with the following structure:

```json
{
  "items": [
    {
      "name": "fieldName",
      "type": "fieldType",
      "pattern": "optionalPattern"
    }
  ],
  "min": 2,
  "max": 5
}
```

### Field Types

| Type | Description | Example |
|------|-------------|---------|
| `number` | Generates a random number between 1 and 100 | `{"type": "number"}` |
| `string` | Generates a random string with prefix | `{"type": "string"}` |
| `regex` | Chooses from pipe-separated values | `{"type": "regex", "pattern": "male|female"}` |
| `boolean` | Generates true or false randomly | `{"type": "boolean"}` |

### Example Configuration

See `EXAMPLE_CONFIG.json` for a complete example.

```json
{
  "items": [
    {
      "name": "age",
      "type": "number"
    },
    {
      "name": "name",
      "type": "string"
    },
    {
      "name": "sex",
      "type": "regex",
      "pattern": "male|female"
    }
  ],
  "min": 2,
  "max": 5
}
```

This configuration will generate an array like:

```json
[
  {
    "age": 25,
    "name": "value_42",
    "sex": "male"
  },
  {
    "age": 30,
    "name": "value_17",
    "sex": "female"
  }
]
```

The array will contain between 2 and 5 items.

## Usage with Pact

### JavaScript/TypeScript (using @pact-foundation/pact)

```javascript
const { PactV3 } = require('@pact-foundation/pact');

const pact = new PactV3({
  consumer: 'MyConsumer',
  provider: 'MyProvider',
  plugin: './pact-array-generator-plugin',
});

await pact.addInteraction('get users')
  .uponReceiving('a request for users')
  .withRequest({
    method: 'GET',
    path: '/users',
  })
  .willRespondWith({
    status: 200,
    headers: { 'Content-Type': 'application/json' },
    body: {
      users: pact.plugin('array-generator', {
        items: [
          { name: 'age', type: 'number' },
          { name: 'name', type: 'string' },
          { name: 'sex', type: 'regex', pattern: 'male|female' }
        ],
        min: 2,
        max: 5
      })
    }
  });

await pact.executeTest(model => {
  // Your test implementation
});

await pact.finalize();
```

### Ruby (using pact-support)

```ruby
consumer('MyConsumer') do
  has_pact_with('MyProvider') do
    mock_service(:consumer) do |interaction|
      interaction
        .upon_receiving('a request for users')
        .with(
          method: 'GET',
          path: '/users'
        )
        .will_respond_with(
          status: 200,
          headers: { 'Content-Type' => 'application/json' },
          body: {
            users: pact.plugin('array-generator', {
              items: [
                { name: 'age', type: 'number' },
                { name: 'name', type: 'string' },
                { name: 'sex', type: 'regex', pattern: 'male|female' }
              ],
              min: 2,
              max: 5
            })
          }
        )
    end
  end
end
```

## Running Tests

### Unit tests

```bash
cargo test --lib
```

### Integration tests

```bash
cargo test --manifest-path tests/Cargo.toml
```

### All tests

```bash
cargo test
```

## Development

### Prerequisites

- Rust (latest stable version)
- Cargo
- Protobuf compiler (protoc)

### Building

```bash
cargo build
```

### Running the plugin

```bash
cargo run
```

This will start the gRPC server and output the port number in JSON format.

## License

MIT

## Contributing

Pull requests are welcome. For major changes, please open an issue first to discuss what you would like to change.

Please make sure to update tests as appropriate.
