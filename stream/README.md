# Stream

## test the flux

```bash
docker run -d -p 1935:1935 --name rtmp-server tiangolo/nginx-rtmp
```

```bash
cargo run -p soma-stream -- \
  --scene ambients/focus.json \
  --rtmp-url "rtmp://a.rtmp.youtube.com/live2/YOUR-STREAM-KEY"
```