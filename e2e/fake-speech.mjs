// Stand-in for the speech services in UI tests: an OpenAI-compatible speech-to-text endpoint
// and Ollama's chat endpoint, with fixed answers. Start Temgi with
// STT_URL=http://localhost:8099/v1 OLLAMA_URL=http://localhost:8099 TRANSCRIPT_GRACE_SECS=1.
import { createServer } from 'node:http';

const PORT = Number(process.env.FAKE_SPEECH_PORT ?? 8099);
export const SPOKEN = 'We agreed to ship the login fix on Friday.';
export const NOTES = '## Summary\nThe team planned the login fix.\n\n## Decisions\n- Ship on Friday\n\n## Action items\n- Ala: release the fix';

createServer((req, res) => {
  req.resume();
  req.on('end', () => {
    const reply = (body) => {
      res.writeHead(200, { 'content-type': 'application/json' });
      res.end(JSON.stringify(body));
    };
    if (req.method === 'POST' && req.url === '/v1/audio/transcriptions') return reply({ text: SPOKEN });
    if (req.method === 'POST' && req.url === '/api/chat') return reply({ message: { role: 'assistant', content: NOTES } });
    res.writeHead(404).end();
  });
}).listen(PORT, () => console.log(`fake speech on :${PORT}`));
