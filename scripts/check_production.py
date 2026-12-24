#!/usr/bin/env python3
"""Public deployment smoke/security checks; never authenticates or creates test data."""
import argparse
import json
import pathlib
import urllib.error
import urllib.request
from jsonschema import Draft202012Validator

parser = argparse.ArgumentParser()
parser.add_argument('--base-url', default='https://duoslav.com')
parser.add_argument('--expect-expansion', action='store_true', help='require all 81 original A1-C2 courses')
args = parser.parse_args()
base = args.base_url.rstrip('/')
if not base.startswith('https://'):
    raise SystemExit('Production checks require verified HTTPS')
spec = json.loads((pathlib.Path(__file__).resolve().parents[1] / 'contracts/openapi.yaml').read_text())

def call(path, status, schema=None, body=None):
    data = json.dumps(body).encode() if body is not None else None
    request = urllib.request.Request(base + path, data=data, headers={'Origin': base, 'Content-Type': 'application/json'})
    try:
        response = urllib.request.urlopen(request, timeout=20)
    except urllib.error.HTTPError as error:
        response = error
    with response:
        assert response.status == status, (path, response.status, status)
        payload = json.load(response)
        if schema:
            Draft202012Validator({'$ref': '#/components/schemas/' + schema, 'components': spec['components']}).validate(payload)
        if path.startswith('/api/v1/'):
            assert 'no-store' in response.headers.get('Cache-Control', ''), path
        return payload

assert call('/api/v1/health/ready', 200)['status'] == 'ready'
assert call('/healthz', 200)['status'] == 'ok'
for locale in ['tr', 'ru']:
    curriculum = call('/api/v1/curriculum?locale=' + locale, 200, 'Curriculum')
    assert len(curriculum['lessons']) >= 254
    assert len([l for l in curriculum['lessons'] if l['id'].isdecimal()]) == 254
    if args.expect_expansion:
        courses = [l for l in curriculum['lessons'] if l['id'].startswith('skills-')]
        assert len(courses) == 81
        for level in ['L0', 'L1', 'L2', 'L3', 'L4']:
            assert len([l for l in courses if l['level'] == level]) == 15
        assert len([l for l in courses if l['level'] == 'L5']) == 6
        course = call('/api/v1/lessons/skills-c1-capstone-briefing?locale=' + locale, 200, 'Lesson')
        assert len(course['questions']) == 11
        assert course['teaching']['editorial_status'] == 'original_unreviewed'
        assert len(course['teaching']['sources']) >= 3
        assert all('answers' not in q and 'canonical' not in q for q in course['questions'])
    assert all(lesson['id'] != '__test_listening__' for lesson in curriculum['lessons'])
    lesson = call('/api/v1/lessons/83?locale=' + locale, 200, 'Lesson')
    for question in lesson['questions']:
        assert 'answers' not in question and 'canonical' not in question
        if question['type'] == 'dict':
            assert question['audio']['status'] == 'verified' and question['audio']['url'].endswith('.mp3')
            assert 'speech_text' not in question['audio']
for path in ['/auth/me', '/progress', '/reviews', '/learning-insights', '/writing-submissions', '/admin/writing-submissions', '/admin/new-lessons', '/admin/lessons']:
    call('/api/v1' + path, 401, 'Error')
for path in ['/lessons/__test_listening__', '/test-fixtures/listening.wav']:
    call('/api/v1' + path, 404, 'Error')
# Production must reject the official dummy token. No valid challenge => no user/job/session.
for action in ['register', 'login']:
    call('/api/v1/auth/' + action, 403, 'Error', {'email': 'deployment-denial@example.test', 'password': 'never-created-test-password', 'turnstile_token': 'XXXX.DUMMY.TOKEN.XXXX'})
print('PASS: verified HTTPS, frontend/API health, TR/RU curriculum schemas, auth/admin denial, no answer keys/test media, production dummy-token rejection')
