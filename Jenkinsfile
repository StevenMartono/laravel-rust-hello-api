pipeline {
    agent {
        node {
            label 'general-agent'
        }
    }

    environment {
        // GHCR target — lowercase, OCI requires it.
        REGISTRY = 'ghcr.io'
        IMAGE_NAME = 'ghcr.io/stevenmartono/laravel-rust-hello-api'
        GITHUB_CREDS = credentials('26e58658-7654-4506-9e85-6ef3da0c37e7')
    }

    stages {
        stage('Checkout') {
            steps {
                checkout scm
            }
        }

        stage('Build & Push to GHCR') {
            steps {
                container('buildkit') {
                    sh '''
                        # Fix git safe directory ownership between jnlp user and container user
                        git config --global --add safe.directory "${WORKSPACE}"

                        COMMIT_SHA=$(git rev-parse --short HEAD)
                        echo "--- commit: ${COMMIT_SHA}"

                        # One name field, comma-separated tags: build once, push both.
                        NAMES="${IMAGE_NAME}:${COMMIT_SHA},${IMAGE_NAME}:latest"
                        echo "Target images to push: ${NAMES}"

                        # Docker auth config for GHCR inside the BuildKit container
                        mkdir -p ~/.docker
                        AUTH=$(echo -n "${GITHUB_CREDS_USR}:${GITHUB_CREDS_PSW}" | base64 | tr -d '\\n')
                        cat <<EOF > ~/.docker/config.json
{
  "auths": {
    "https://${REGISTRY}": {
      "auth": "${AUTH}"
    }
  }
}
EOF

                        # Build and push both tags in one build. The metadata file carries the
                        # manifest digest so the deploy job can cross-check the exact image.
                        buildctl-daemonless.sh build \\
                            --frontend dockerfile.v0 \\
                            --local context=. \\
                            --local dockerfile=. \\
                            --metadata-file ./build-metadata.json \\
                            --output "type=image,name=${NAMES},push=true"

                        DIGEST=$(grep -o '"containerimage.digest": *"[^"]*"' ./build-metadata.json | head -1 | sed 's/.*: *"/"/')
                        echo "--- image digest: ${DIGEST}"
                        echo "--- tags pushed: ${NAMES}"

                        rm -rf ~/.docker
                    '''
                }
            }
        }
    }

    post {
        success {
            echo 'Successfully built and pushed image to GitHub Container Registry (GHCR).'
        }
        failure {
            echo 'Build or push to registry failed.'
        }
    }
}
