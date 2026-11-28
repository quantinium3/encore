import { signal, Text } from 'nsh';
import { Counter, Format } from 'encore-native';
import { Badge } from 'encore-ui';

const counter = new Counter();

export function PressCounter() {
	const count = signal(counter.count);
	return (
		<>
			<Text class="text-foreground" style={{ fontSize: 22 }}>
				{count() ? `Pressed ${Format.times(count())}` : 'Not pressed yet'}
			</Text>
			<Badge label="Press me" onPress={() => count.set(counter.increment())} />
		</>
	);
}
